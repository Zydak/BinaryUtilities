use super::operands::{Arch, AsmError, Immediate, Memory, MemoryBase, Operand};
use super::registers::{OperandSize, Reg32, Reg64, Register};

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
const MODRM_X64_RM_RIP_RELATIVE: u8 = 0b101;
const MODRM_X86_RM_DISP32: u8 = 0b101;
const SIB_NO_INDEX: u8 = 0b100;
const SIB_NO_BASE_DISP32: u8 = 0b101;

#[derive(Clone, Copy)]
pub(super) enum RegImmMode {
    ModRm { opcode_8: u8, opcode: u8, op_ext: u8 }, // 32bit only
    OpcodeReg { base_8: u8, base: u8 },             // Allows 64bit
}

#[derive(Clone, Copy)]
pub(super) struct OpEncoding {
    pub(super) rm_reg: (u8, u8),
    pub(super) reg_rm: (u8, u8),
    pub(super) mem_imm: (u8, u8, u8),
    pub(super) reg_imm: RegImmMode,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum StackOp {
    Push,
    Pop,
}

#[derive(Clone, Copy)]
enum ModRmReg {
    Reg(Register),
    OpcodeExt(u8),
}

impl ModRmReg {
    fn field_bits(self) -> u8 {
        match self {
            ModRmReg::Reg(reg) => reg.id,
            ModRmReg::OpcodeExt(ext) => ext,
        }
    }

    fn rex_r(self) -> bool {
        match self {
            ModRmReg::Reg(reg) => (reg.id & 0b1000) != 0,
            ModRmReg::OpcodeExt(_) => false,
        }
    }

    fn requires_rex(self) -> bool {
        match self {
            ModRmReg::Reg(reg) => reg.requires_rex(),
            ModRmReg::OpcodeExt(_) => false,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RexW {
    Auto,
    Suppress,
}

#[derive(Clone, Copy)]
struct RexConfig {
    w: RexW,
    r: bool,
    b: bool,
    force_rex: bool,
}

impl Default for RexConfig {
    fn default() -> Self {
        Self { w: RexW::Auto, r: false, b: false, force_rex: false }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Imm64Mode {
    Allow64Bit,
    SignExtend32,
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

fn validate_operand_for_arch(arch: Arch, operand: Operand) -> Result<(), AsmError> {
    let unsupported = || Err(AsmError::UnsupportedInMode { arch, operand });

    match (arch, operand) {
        (Arch::X86, Operand::Reg(reg)) => {
            if reg.size == OperandSize::Bit64 || reg.id >= 8 || reg.requires_rex() {
                return unsupported();
            }
        }
        (Arch::X86, Operand::Mem(mem)) => {
            if mem.size == OperandSize::Bit64 {
                return unsupported();
            }
            if let MemoryBase::Reg(base) = mem.base {
                if base.size != OperandSize::Bit32 || base.id >= 8 {
                    return unsupported();
                }
            }
        }
        (Arch::X86_64, Operand::Mem(mem)) => {
            if let MemoryBase::Reg(base) = mem.base {
                if base.size != OperandSize::Bit64 && base.size != OperandSize::Bit32 {
                    return unsupported();
                }
            }
        }
        _ => {}
    }

    Ok(())
}

fn push_prefix_and_rex(output: &mut Vec<u8>, arch: Arch, size: OperandSize, rex: RexConfig) {
    if size == OperandSize::Bit16 {
        output.push(0x66); // 16 bit prefix
    }

    if arch == Arch::X86_64 {
        let w = rex.w == RexW::Auto && size == OperandSize::Bit64;
        if w || rex.r || rex.b || rex.force_rex {
            output.push(create_rex_byte(w, rex.r, false, rex.b));
        }
    }
}

fn encode_reg_reg(
    arch: Arch,
    opcode: u8,
    dst: Register,
    src: Register,
) -> Result<Vec<u8>, AsmError> {
    if dst.size != src.size {
        return Err(AsmError::SizeMismatch { dst: dst.size, src: src.size });
    }

    let mut output = Vec::new();
    push_prefix_and_rex(
        &mut output,
        arch,
        dst.size,
        RexConfig {
            r: (src.id & 0b1000) != 0,
            b: (dst.id & 0b1000) != 0,
            force_rex: dst.requires_rex() || src.requires_rex(),
            ..Default::default()
        },
    );
    output.push(opcode);
    output.push(create_modrm_byte(Mod::Register, src.id, dst.id));

    Ok(output)
}

fn encode_imm_bytes(
    size: OperandSize,
    imm: Immediate,
    imm64_mode: Imm64Mode,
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
        (OperandSize::Bit64, Immediate::Unsigned(v)) if imm64_mode == Imm64Mode::Allow64Bit => {
            Ok(v.to_le_bytes().to_vec())
        }
        (OperandSize::Bit64, Immediate::Signed(v)) if imm64_mode == Imm64Mode::Allow64Bit => {
            Ok(v.to_le_bytes().to_vec())
        }
        (OperandSize::Bit64, Immediate::Unsigned(v)) => {
            i32::try_from(v as i64).map(|n| n.to_le_bytes().to_vec()).map_err(|_| out_of_range())
        }
        (OperandSize::Bit64, Immediate::Signed(v)) => {
            i32::try_from(v).map(|n| n.to_le_bytes().to_vec()).map_err(|_| out_of_range())
        }
        (OperandSize::Bit128, _) => Err(out_of_range()),
    }
}

fn encode_reg_imm(
    arch: Arch,
    mode: RegImmMode,
    dst: Register,
    imm: Immediate,
) -> Result<Vec<u8>, AsmError> {
    let mut output = Vec::new();
    push_prefix_and_rex(
        &mut output,
        arch,
        dst.size,
        RexConfig {
            b: (dst.id & 0b1000) != 0,
            force_rex: dst.requires_rex(),
            ..Default::default()
        },
    );

    let imm64_mode = match mode {
        RegImmMode::OpcodeReg { base_8, base } => {
            // mov reg <- imm has a dedicated opcode (base + reg_id) with no ModR/M byte.
            let opcode_base = if dst.size == OperandSize::Bit8 { base_8 } else { base };
            output.push(opcode_base + (dst.id & 0b111));
            Imm64Mode::Allow64Bit
        }
        RegImmMode::ModRm { opcode_8, opcode, op_ext } => {
            // 0x81/0x80 op is decoded differently, it takes immediate by default, and then uses R in modrm byte to decode the actual operation.
            // So for example (Mod::Register, 0, id) means ADD, (Mod::Register, 5, id) means SUB
            let op = if dst.size == OperandSize::Bit8 { opcode_8 } else { opcode };
            output.push(op);
            output.push(create_modrm_byte(Mod::Register, op_ext, dst.id));
            Imm64Mode::SignExtend32
        }
    };

    output.extend_from_slice(&encode_imm_bytes(dst.size, imm, imm64_mode)?);
    Ok(output)
}

fn encode_mem_imm(
    arch: Arch,
    (opcode_8, opcode, op_ext): (u8, u8, u8),
    dst: Memory,
    imm: Immediate,
) -> Result<Vec<u8>, AsmError> {
    let imm_bytes = encode_imm_bytes(dst.size, imm, Imm64Mode::SignExtend32)?;

    let op = if dst.size == OperandSize::Bit8 { opcode_8 } else { opcode };
    let mut output = encode_mem_opcode(arch, op, ModRmReg::OpcodeExt(op_ext), RexW::Auto, dst);
    output.extend_from_slice(&imm_bytes);
    Ok(output)
}

fn push_mem_prefixes(output: &mut Vec<u8>, arch: Arch, reg: ModRmReg, rex_w: RexW, mem: Memory) {
    if arch == Arch::X86_64 {
        if let MemoryBase::Reg(base_reg) = mem.base {
            if base_reg.size == OperandSize::Bit32 {
                // Address size override prefix enables 32bit base pointers like [eax] in 64bit mode.
                output.push(0x67);
            }
        }
    }

    let b = match mem.base {
        MemoryBase::Reg(base_reg) => (base_reg.id & 0b1000) != 0,
        MemoryBase::Addr32(_) => false,
    };
    push_prefix_and_rex(
        output,
        arch,
        mem.size,
        RexConfig { w: rex_w, r: reg.rex_r(), b, force_rex: reg.requires_rex() },
    );
}

fn emit_modrm_mem(output: &mut Vec<u8>, arch: Arch, reg: ModRmReg, mem: Memory) {
    let reg_field = reg.field_bits();
    match mem.base {
        // Super confusing shit right here:
        // When doing Mod::Memory ([reg] or [address]) the cpu decodes rm normally, UNLESS it's 4 or 5 (RSP/R12 or RBP/R13)
        // because these bitches ran out of bytes to decode shit.
        //
        //  4 - STOP: Read SIB byte for info, not [RSP]
        //  5 - STOP: Read next 4 bytes and do [RIP + offset], not [RBP] (or [disp32] in 32bit x86)
        //
        // In the case of 5, we can't do Mod::Memory since it would read [rip + next 4 bytes] (or [disp32] in x86)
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
            let memory_reg_low_bits = memory_base_reg.id & 0b111;
            if memory_reg_low_bits == 4 {
                // Mod::Memory + rm=4 is SIB byte mode.
                output.push(create_modrm_byte(Mod::Memory, reg_field, MODRM_RM_SIB));
                output.push(create_sib_byte(SibScale::Scale1, SIB_NO_INDEX, memory_reg_low_bits));
            } else if memory_reg_low_bits == 5 {
                // Mod::Memory + rm=5 is RIP relative (x86_64) or disp32 (x86); encode [EBP/RBP/R13] as [reg + 0].
                output.push(create_modrm_byte(
                    Mod::MemoryDisp8,
                    reg_field,
                    MODRM_X64_RM_RIP_RELATIVE,
                ));
                output.push(0x00);
            } else {
                // Normal case, CPU will just dereference the register
                output.push(create_modrm_byte(Mod::Memory, reg_field, memory_reg_low_bits));
            }
        }
        MemoryBase::Addr32(addr) => {
            match arch {
                // Here there is no register at all, so put 4 into RM to read the SIB byte,
                // then set base=5, that tells the CPU to read a 4 byte absolute address.
                Arch::X86_64 => {
                    output.push(create_modrm_byte(Mod::Memory, reg_field, MODRM_RM_SIB));
                    output.push(create_sib_byte(
                        SibScale::Scale1,
                        SIB_NO_INDEX,
                        SIB_NO_BASE_DISP32,
                    ));
                }
                // In 32bit x86 there is no SIB byte, and rm=5 is displacement directly, so just use that
                Arch::X86 => {
                    output.push(create_modrm_byte(Mod::Memory, reg_field, MODRM_X86_RM_DISP32));
                }
            }
            output.extend_from_slice(&addr.to_le_bytes());
        }
    }
}

fn encode_mem_opcode(arch: Arch, opcode: u8, reg: ModRmReg, rex_w: RexW, mem: Memory) -> Vec<u8> {
    let mut output = Vec::new();
    push_mem_prefixes(&mut output, arch, reg, rex_w, mem);
    output.push(opcode);
    emit_modrm_mem(&mut output, arch, reg, mem);
    output
}

pub(super) fn encode_two_operands_op(
    arch: Arch,
    spec: OpEncoding,
    dst: impl Into<Operand>,
    src: impl Into<Operand>,
) -> Result<Vec<u8>, AsmError> {
    let dst = dst.into();
    let src = src.into();
    validate_operand_for_arch(arch, dst)?;
    validate_operand_for_arch(arch, src)?;
    for operand in [dst, src] {
        let is_simd = match operand {
            Operand::Reg(reg) => reg.size == OperandSize::Bit128,
            Operand::Mem(mem) => mem.size == OperandSize::Bit128,
            Operand::Imm(_) => false,
        };
        if is_simd {
            return Err(AsmError::UnsupportedOperand { operand });
        }
    }

    let pick_opcode = |(op8, op): (u8, u8), size: OperandSize| {
        if size == OperandSize::Bit8 { op8 } else { op }
    };

    match (dst, src) {
        (Operand::Reg(dst_reg), Operand::Reg(src_reg)) => {
            encode_reg_reg(arch, pick_opcode(spec.rm_reg, dst_reg.size), dst_reg, src_reg)
        }
        (Operand::Reg(dst_reg), Operand::Imm(imm)) => {
            encode_reg_imm(arch, spec.reg_imm, dst_reg, imm)
        }
        (Operand::Mem(dst_mem), Operand::Reg(src_reg)) => {
            if dst_mem.size != src_reg.size {
                return Err(AsmError::SizeMismatch { dst: dst_mem.size, src: src_reg.size });
            }
            Ok(encode_mem_opcode(
                arch,
                pick_opcode(spec.rm_reg, dst_mem.size),
                ModRmReg::Reg(src_reg),
                RexW::Auto,
                dst_mem,
            ))
        }
        (Operand::Reg(dst_reg), Operand::Mem(src_mem)) => {
            if dst_reg.size != src_mem.size {
                return Err(AsmError::SizeMismatch { dst: dst_reg.size, src: src_mem.size });
            }
            Ok(encode_mem_opcode(
                arch,
                pick_opcode(spec.reg_rm, dst_reg.size),
                ModRmReg::Reg(dst_reg),
                RexW::Auto,
                src_mem,
            ))
        }
        (Operand::Mem(dst_mem), Operand::Imm(imm)) => {
            encode_mem_imm(arch, spec.mem_imm, dst_mem, imm)
        }
        (op1, op2) => Err(AsmError::UnsupportedOperands { dst: op1, src: op2 }),
    }
}

fn validate_stack_size(arch: Arch, operand: Operand, size: OperandSize) -> Result<(), AsmError> {
    match (arch, size) {
        (Arch::X86_64, OperandSize::Bit64 | OperandSize::Bit16) => Ok(()),
        (Arch::X86, OperandSize::Bit32 | OperandSize::Bit16) => Ok(()),
        (Arch::X86_64, OperandSize::Bit32) => Err(AsmError::UnsupportedInMode { arch, operand }),
        _ => Err(AsmError::UnsupportedOperand { operand }),
    }
}

fn encode_xmm_stack_op(arch: Arch, op: StackOp, reg: Register) -> Result<Vec<u8>, AsmError> {
    let sp_reg: Register = match arch {
        Arch::X86_64 => Reg64::RSP.into(),
        Arch::X86 => Reg32::ESP.into(),
    };
    let sp_mem = Memory::reg(sp_reg, OperandSize::Bit128);
    let imm16 = Immediate::Unsigned(16);

    let mut output = Vec::new();
    match op {
        StackOp::Push => {
            let sub_mode = RegImmMode::ModRm { opcode_8: 0x80, opcode: 0x81, op_ext: 5 };
            output.extend_from_slice(&encode_reg_imm(arch, sub_mode, sp_reg, imm16)?);
            output.extend_from_slice(&encode_movups(arch, sp_mem, reg)?);
        }
        StackOp::Pop => {
            let add_mode = RegImmMode::ModRm { opcode_8: 0x80, opcode: 0x81, op_ext: 0 };
            output.extend_from_slice(&encode_movups(arch, reg, sp_mem)?);
            output.extend_from_slice(&encode_reg_imm(arch, add_mode, sp_reg, imm16)?);
        }
    }
    Ok(output)
}

pub(super) fn encode_stack_op(
    arch: Arch,
    op: StackOp,
    operand: impl Into<Operand>,
) -> Result<Vec<u8>, AsmError> {
    let operand = operand.into();
    validate_operand_for_arch(arch, operand)?;

    match operand {
        Operand::Reg(reg) if reg.size == OperandSize::Bit128 => encode_xmm_stack_op(arch, op, reg),
        Operand::Reg(reg) => {
            validate_stack_size(arch, operand, reg.size)?;
            let mut output = Vec::new();
            push_prefix_and_rex(
                &mut output,
                arch,
                reg.size,
                RexConfig { w: RexW::Suppress, b: (reg.id & 0b1000) != 0, ..Default::default() },
            );
            let base_opcode = match op {
                StackOp::Push => 0x50,
                StackOp::Pop => 0x58,
            };
            output.push(base_opcode + (reg.id & 0b111));
            Ok(output)
        }
        Operand::Mem(mem) => {
            validate_stack_size(arch, operand, mem.size)?;
            let (opcode, op_ext) = match op {
                StackOp::Push => (0xFF, 6),
                StackOp::Pop => (0x8F, 0),
            };
            Ok(encode_mem_opcode(arch, opcode, ModRmReg::OpcodeExt(op_ext), RexW::Suppress, mem))
        }
        Operand::Imm(imm) => {
            if op == StackOp::Pop {
                return Err(AsmError::UnsupportedOperand { operand });
            }

            let short_imm8 = match imm {
                Immediate::Signed(v) => i8::try_from(v).ok().map(|b| b as u8),
                Immediate::Unsigned(v) => (v <= i8::MAX as u64).then_some(v as u8),
            };
            if let Some(byte) = short_imm8 {
                return Ok(vec![0x6A, byte]);
            }

            let target_size = match arch {
                Arch::X86_64 => OperandSize::Bit64,
                Arch::X86 => OperandSize::Bit32,
            };
            let imm_bytes = encode_imm_bytes(target_size, imm, Imm64Mode::SignExtend32)?;
            let mut output = Vec::with_capacity(5);
            output.push(0x68);
            output.extend_from_slice(&imm_bytes);
            Ok(output)
        }
    }
}

fn encode_movups_mem(arch: Arch, opcode: u8, reg: Register, mem: Memory) -> Vec<u8> {
    let mut output = Vec::new();
    let modrm_reg = ModRmReg::Reg(reg);
    push_mem_prefixes(&mut output, arch, modrm_reg, RexW::Suppress, mem);
    output.extend_from_slice(&[0x0F, opcode]);
    emit_modrm_mem(&mut output, arch, modrm_reg, mem);
    output
}

pub(super) fn encode_movups(
    arch: Arch,
    dst: impl Into<Operand>,
    src: impl Into<Operand>,
) -> Result<Vec<u8>, AsmError> {
    let dst = dst.into();
    let src = src.into();
    validate_operand_for_arch(arch, dst)?;
    validate_operand_for_arch(arch, src)?;

    match (dst, src) {
        (Operand::Reg(dst_reg), Operand::Reg(src_reg)) => {
            if dst_reg.size != OperandSize::Bit128 {
                return Err(AsmError::UnsupportedOperand { operand: dst });
            }
            if src_reg.size != OperandSize::Bit128 {
                return Err(AsmError::UnsupportedOperand { operand: src });
            }
            let mut output = Vec::new();
            push_prefix_and_rex(
                &mut output,
                arch,
                OperandSize::Bit128,
                RexConfig {
                    w: RexW::Suppress,
                    r: (dst_reg.id & 0b1000) != 0,
                    b: (src_reg.id & 0b1000) != 0,
                    force_rex: false,
                },
            );
            output.extend_from_slice(&[0x0F, 0x10]);
            output.push(create_modrm_byte(Mod::Register, dst_reg.id, src_reg.id));
            Ok(output)
        }
        (Operand::Mem(dst_mem), Operand::Reg(src_reg)) => {
            if src_reg.size != OperandSize::Bit128 {
                return Err(AsmError::UnsupportedOperand { operand: src });
            }
            if dst_mem.size != OperandSize::Bit128 {
                return Err(AsmError::SizeMismatch { dst: dst_mem.size, src: src_reg.size });
            }
            Ok(encode_movups_mem(arch, 0x11, src_reg, dst_mem))
        }
        (Operand::Reg(dst_reg), Operand::Mem(src_mem)) => {
            if dst_reg.size != OperandSize::Bit128 {
                return Err(AsmError::UnsupportedOperand { operand: dst });
            }
            if src_mem.size != OperandSize::Bit128 {
                return Err(AsmError::SizeMismatch { dst: dst_reg.size, src: src_mem.size });
            }
            Ok(encode_movups_mem(arch, 0x10, dst_reg, src_mem))
        }
        (op1, op2) => Err(AsmError::UnsupportedOperands { dst: op1, src: op2 }),
    }
}
