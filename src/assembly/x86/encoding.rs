use super::operands::{AsmError, Immediate, Memory, MemoryBase, Operand};
use super::registers::{OperandSize, Register};

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mod {
    Memory = 0b00,
    MemoryDisp8 = 0b01,
    MemoryDisp32 = 0b10,
    Register = 0b11,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SibScale {
    Scale1 = 0b00,
    Scale2 = 0b01,
    Scale4 = 0b10,
    Scale8 = 0b11,
}

const MODRM_RM_SIB: u8 = 0b100;
const MODRM_RM_RIP_REL: u8 = 0b101;
const SIB_NO_INDEX: u8 = 0b100;
const SIB_NO_BASE_DISP32: u8 = 0b101;

#[derive(Clone, Copy)]
pub(super) enum RegImmMode {
    ModRm { opcode_8: u8, opcode: u8, op_ext: u8 },
    OpcodeReg { base_8: u8, base: u8 },
}

#[derive(Clone, Copy)]
pub(super) struct OpEncoding {
    pub(super) rm_reg: (u8, u8),
    pub(super) reg_rm: (u8, u8),
    pub(super) mem_imm: (u8, u8, u8),
    pub(super) reg_imm: RegImmMode,
}

// W - extend to 64 bit
// R - extend reg field (R8-R15)
// X - extend SIB index register (R8-R15)
// B - extend rm field (R8-R15)
fn create_rex_byte(w: bool, r: bool, x: bool, b: bool) -> u8 {
    0b01000000 | ((w as u8) << 3) | ((r as u8) << 2) | ((x as u8) << 1) | (b as u8)
}

fn create_modrm_byte(mode: Mod, register: u8, register_memory: u8) -> u8 {
    (((mode as u8) & 0b11) << 6) | ((register & 0b111) << 3) | (register_memory & 0b111)
}

fn create_sib_byte(scale: SibScale, index: u8, base: u8) -> u8 {
    (((scale as u8) & 0b11) << 6) | ((index & 0b111) << 3) | (base & 0b111)
}

fn push_prefix_and_rex(output: &mut Vec<u8>, size: OperandSize, r: bool, b: bool, force_rex: bool) {
    if size == OperandSize::Bit16 {
        output.push(0x66); // 16 bit prefix
    }

    let w = size == OperandSize::Bit64;
    if w || r || b || force_rex {
        output.push(create_rex_byte(w, r, false, b));
    }
}

fn encode_reg_reg(opcode: u8, dst: Register, src: Register) -> Result<Vec<u8>, AsmError> {
    if dst.size != src.size {
        return Err(AsmError::SizeMismatch { dst: dst.size, src: src.size });
    }

    let mut output = Vec::new();
    push_prefix_and_rex(
        &mut output,
        dst.size,
        (src.id & 0b1000) != 0,
        (dst.id & 0b1000) != 0,
        dst.requires_rex() || src.requires_rex(),
    );
    output.push(opcode);
    output.push(create_modrm_byte(Mod::Register, src.id, dst.id));

    Ok(output)
}

fn encode_imm_bytes(
    size: OperandSize,
    imm: Immediate,
    allow_64bit: bool,
) -> Result<Vec<u8>, AsmError> {
    let out_of_range = || AsmError::ImmediateOutOfRange { size, value: imm };

    match (size, imm) {
        (OperandSize::Bit8, Immediate::Unsigned(v)) => {
            u8::try_from(v).map(|n| vec![n]).map_err(|_| out_of_range())
        }
        (OperandSize::Bit8, Immediate::Signed(v)) => {
            i8::try_from(v).map(|n| vec![n as u8]).map_err(|_| out_of_range())
        }
        (OperandSize::Bit16, Immediate::Unsigned(v)) => {
            u16::try_from(v).map(|n| n.to_le_bytes().to_vec()).map_err(|_| out_of_range())
        }
        (OperandSize::Bit16, Immediate::Signed(v)) => {
            i16::try_from(v).map(|n| n.to_le_bytes().to_vec()).map_err(|_| out_of_range())
        }
        (OperandSize::Bit32, Immediate::Unsigned(v)) => {
            u32::try_from(v).map(|n| n.to_le_bytes().to_vec()).map_err(|_| out_of_range())
        }
        (OperandSize::Bit32, Immediate::Signed(v)) => {
            i32::try_from(v).map(|n| n.to_le_bytes().to_vec()).map_err(|_| out_of_range())
        }
        (OperandSize::Bit64, Immediate::Unsigned(v)) if allow_64bit => Ok(v.to_le_bytes().to_vec()),
        (OperandSize::Bit64, Immediate::Signed(v)) if allow_64bit => Ok(v.to_le_bytes().to_vec()),
        (OperandSize::Bit64, Immediate::Unsigned(v)) => {
            i32::try_from(v as i64).map(|n| n.to_le_bytes().to_vec()).map_err(|_| out_of_range())
        }
        (OperandSize::Bit64, Immediate::Signed(v)) => {
            i32::try_from(v).map(|n| n.to_le_bytes().to_vec()).map_err(|_| out_of_range())
        }
    }
}

fn encode_reg_imm(mode: RegImmMode, dst: Register, imm: Immediate) -> Result<Vec<u8>, AsmError> {
    let mut output = Vec::new();
    push_prefix_and_rex(&mut output, dst.size, false, (dst.id & 0b1000) != 0, dst.requires_rex());

    let allow_64bit = match mode {
        RegImmMode::OpcodeReg { base_8, base } => {
            // mov reg <- imm has a dedicated opcode (base + reg_id) with no ModR/M byte.
            let opcode_base = if dst.size == OperandSize::Bit8 { base_8 } else { base };
            output.push(opcode_base + (dst.id & 0b111));
            true
        }
        RegImmMode::ModRm { opcode_8, opcode, op_ext } => {
            // 0x81/0x80 op is decoded differently, it takes immediate by default, and then uses R in modrm byte to decode the actual operation.
            // So for example (Mod::Register, 0, id) means ADD, (Mod::Register, 5, id) means SUB
            let op = if dst.size == OperandSize::Bit8 { opcode_8 } else { opcode };
            output.push(op);
            output.push(create_modrm_byte(Mod::Register, op_ext, dst.id));
            false
        }
    };

    output.extend_from_slice(&encode_imm_bytes(dst.size, imm, allow_64bit)?);
    Ok(output)
}

fn encode_mem_imm(
    (opcode_8, opcode, op_ext): (u8, u8, u8),
    dst: Memory,
    imm: Immediate,
) -> Result<Vec<u8>, AsmError> {
    let imm_bytes = encode_imm_bytes(dst.size, imm, false)?;

    let op = if dst.size == OperandSize::Bit8 { opcode_8 } else { opcode };
    let mut output = encode_mem_opcode(op, dst.size, op_ext, false, dst);
    output.extend_from_slice(&imm_bytes);
    Ok(output)
}

fn encode_mem_opcode(
    opcode: u8,
    size: OperandSize,
    reg_field: u8,
    reg_is_register: bool,
    mem: Memory,
) -> Vec<u8> {
    let mut output = Vec::new();

    let r = reg_is_register && (reg_field & 0b1000) != 0;
    let b = match mem.base {
        MemoryBase::Reg(base_reg) => (base_reg as u8 & 0b1000) != 0,
        MemoryBase::Addr32(_) => false,
    };
    let reg_needs_rex =
        reg_is_register && size == OperandSize::Bit8 && (4..=7).contains(&reg_field);
    push_prefix_and_rex(&mut output, size, r, b, reg_needs_rex);

    output.push(opcode);
    match mem.base {
        // Super confusing shit right here:
        // When doing Mod::Memory ([reg] or [address]) the cpu decodes rm normally, UNLESS it's 4 or 5 (RSP/R12 or RBP/R13)
        // because these bitches ran out of bytes to decode shit.
        //
        //  4 - STOP: Read SIB byte for info, not [RSP]
        //  5 - STOP: Read next 4 bytes and do [RIP + offset], not [RBP]
        //
        // In the case of 5, we can't do Mod::Memory since it would read [rip + next 4 bytes]
        // no matter what, so we have to switch to Mod::MemoryDisp8, which means [reg + 8 bit offset], then we just append 0 as the offset
        // this way it just generates [RBP/R13 + 0], it's the same as just [RBP/R13], and the CPU doesn't stop on 5 there.
        //
        // In the case of 4 it's a bit more complicated, because 4 is hijacked in all 3 memory modes,
        // so we can't use the same trick, BUT, we can just provide the SIB byte as:
        //  00  - scale 1, but doesn't matter since there's no index register
        //  100 - No index register
        //  100 - base register = 4 (RSP/R12)
        //
        // This way it will produce just [rsp] since there is no index register
        //
        MemoryBase::Reg(memory_base_reg) => {
            let memory_reg_base_id = memory_base_reg as u8;
            let memory_reg_low_bits = memory_reg_base_id & 0b111;
            if memory_reg_low_bits == 4 {
                // Mod::Memory + rm=4 is SIB byte mode.
                output.push(create_modrm_byte(Mod::Memory, reg_field, MODRM_RM_SIB));
                output.push(create_sib_byte(SibScale::Scale1, SIB_NO_INDEX, memory_reg_low_bits));
            } else if memory_reg_low_bits == 5 {
                // Mod::Memory + rm=5 is RIP relative mode, encode [RBP]/[R13] as [reg + 0].
                output.push(create_modrm_byte(Mod::MemoryDisp8, reg_field, MODRM_RM_RIP_REL));
                output.push(0x00);
            } else {
                // Normal case, CPU will just dereference the register
                output.push(create_modrm_byte(Mod::Memory, reg_field, memory_reg_low_bits));
            }
        }
        // Here there is no register at all, so put 4 into the RM and set mod to Memory, this way CPU reads
        // the SIB byte, then inside the SIB byte, set base register to 5 (RBP/R13), this tells the
        // CPU: "There is no register, it's 4 byte immediate address, dereference that"
        MemoryBase::Addr32(addr) => {
            // Absolute 32-bit address uses ModR/M rm=4 + SIB(no index, disp32) + disp32.
            output.push(create_modrm_byte(Mod::Memory, reg_field, MODRM_RM_SIB));
            output.push(create_sib_byte(SibScale::Scale1, SIB_NO_INDEX, SIB_NO_BASE_DISP32));
            output.extend_from_slice(&addr.to_le_bytes());
        }
    }

    output
}

pub(super) fn encode_two_operands_op(
    spec: OpEncoding,
    dst: impl Into<Operand>,
    src: impl Into<Operand>,
) -> Result<Vec<u8>, AsmError> {
    let dst = dst.into();
    let src = src.into();
    let pick_opcode = |(op8, op): (u8, u8), size: OperandSize| {
        if size == OperandSize::Bit8 { op8 } else { op }
    };

    match (dst, src) {
        (Operand::Reg(dst_reg), Operand::Reg(src_reg)) => {
            encode_reg_reg(pick_opcode(spec.rm_reg, dst_reg.size), dst_reg, src_reg)
        }
        (Operand::Reg(dst_reg), Operand::Imm(imm)) => encode_reg_imm(spec.reg_imm, dst_reg, imm),
        (Operand::Mem(dst_mem), Operand::Reg(src_reg)) => {
            if dst_mem.size != src_reg.size {
                return Err(AsmError::SizeMismatch { dst: dst_mem.size, src: src_reg.size });
            }
            Ok(encode_mem_opcode(
                pick_opcode(spec.rm_reg, dst_mem.size),
                dst_mem.size,
                src_reg.id,
                true,
                dst_mem,
            ))
        }
        (Operand::Reg(dst_reg), Operand::Mem(src_mem)) => {
            if dst_reg.size != src_mem.size {
                return Err(AsmError::SizeMismatch { dst: dst_reg.size, src: src_mem.size });
            }
            Ok(encode_mem_opcode(
                pick_opcode(spec.reg_rm, dst_reg.size),
                dst_reg.size,
                dst_reg.id,
                true,
                src_mem,
            ))
        }
        (Operand::Mem(dst_mem), Operand::Imm(imm)) => encode_mem_imm(spec.mem_imm, dst_mem, imm),
        (op1, op2) => Err(AsmError::UnsupportedOperands { dst: op1, src: op2 }),
    }
}
