pub(super) mod alu;
pub(super) mod branch;
pub(super) mod mov;
pub(super) mod stack;

use super::operands::{Arch, AsmError, Immediate, Memory, MemoryBase, Operand, SibScale};
use super::registers::{OperandSize, Register};

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Mod {
    Memory = 0b00,
    MemoryDisp8 = 0b01,
    MemoryDisp32 = 0b10,
    Register = 0b11,
}

const MODRM_RM_SIB: u8 = 0b100;
const MODRM_X64_RM_RIP_RELATIVE: u8 = 0b101;
const MODRM_X86_RM_DISP32: u8 = 0b101;
const SIB_NO_INDEX: u8 = 0b100;
const SIB_NO_BASE_DISP32: u8 = 0b101;

#[derive(Clone, Copy)]
pub(super) enum ModRmReg {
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

    fn requires_rex(self) -> bool {
        match self {
            ModRmReg::Reg(reg) => reg.requires_rex(),
            ModRmReg::OpcodeExt(_) => false,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum RexW {
    Auto,
    Suppress,
}

#[derive(Clone, Copy)]
pub(super) struct RexConfig {
    pub(super) w: RexW,
    pub(super) r: bool,
    pub(super) x: bool,
    pub(super) b: bool,
    pub(super) force_rex: bool,
}

impl Default for RexConfig {
    fn default() -> Self {
        Self { w: RexW::Auto, r: false, x: false, b: false, force_rex: false }
    }
}

// W - extend to 64 bit
// R - extend reg field (R8-R15)
// X - extend SIB index register (R8-R15)
// B - extend rm field (R8-R15)
pub(super) fn create_rex_byte(w: bool, r: bool, x: bool, b: bool) -> u8 {
    0b01000000 | ((w as u8) << 3) | ((r as u8) << 2) | ((x as u8) << 1) | (b as u8)
}

pub(super) fn create_modrm_byte(mode: Mod, register: u8, register_memory: u8) -> u8 {
    (((mode as u8) & 0b11) << 6) | ((register & 0b111) << 3) | (register_memory & 0b111)
}

pub(super) fn create_sib_byte(scale: SibScale, index: u8, base: u8) -> u8 {
    (((scale as u8) & 0b11) << 6) | ((index & 0b111) << 3) | (base & 0b111)
}

pub(super) fn validate_operand_for_arch(arch: Arch, operand: Operand) -> Result<(), AsmError> {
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
            match mem.base {
                MemoryBase::Reg(base) if base.size != OperandSize::Bit32 || base.id >= 8 => {
                    return unsupported();
                }
                MemoryBase::RipRelative(_) => return unsupported(),
                MemoryBase::IndexBase(_, index, base, _) => {
                    if index.is_some_and(|r| r.id == 4) {
                        return Err(AsmError::UnsupportedOperand { operand });
                    }
                    if base.is_some_and(|r| r.size != OperandSize::Bit32 || r.id >= 8)
                        || index.is_some_and(|r| r.size != OperandSize::Bit32 || r.id >= 8)
                    {
                        return unsupported();
                    }
                }
                _ => {}
            }
        }
        (Arch::X86_64, Operand::Mem(mem)) => match mem.base {
            MemoryBase::Reg(base) => {
                if base.size != OperandSize::Bit64 && base.size != OperandSize::Bit32 {
                    return unsupported();
                }
            }
            MemoryBase::IndexBase(_, index, base, _) => {
                if index.is_some_and(|r| r.id == 4) {
                    return Err(AsmError::UnsupportedOperand { operand });
                }
                for reg in [base, index].into_iter().flatten() {
                    if reg.size != OperandSize::Bit64 && reg.size != OperandSize::Bit32 {
                        return unsupported();
                    }
                }
                if let (Some(b), Some(i)) = (base, index) {
                    if b.size != i.size {
                        return Err(AsmError::UnsupportedOperand { operand });
                    }
                }
            }
            _ => {}
        },
        _ => {}
    }

    Ok(())
}

pub(super) fn validate_operands(
    arch: Arch,
    dst: impl Into<Operand>,
    src: impl Into<Operand>,
) -> Result<(Operand, Operand), AsmError> {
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
    Ok((dst, src))
}

pub(super) fn pick_sized_opcode(opcode_8: u8, opcode: u8, size: OperandSize) -> u8 {
    if size == OperandSize::Bit8 { opcode_8 } else { opcode }
}

pub(super) fn push_prefix_and_rex(
    output: &mut Vec<u8>,
    arch: Arch,
    size: OperandSize,
    rex: RexConfig,
) {
    if size == OperandSize::Bit16 {
        output.push(0x66);
    }

    if arch == Arch::X86_64 {
        let w = rex.w == RexW::Auto && size == OperandSize::Bit64;
        if w || rex.r || rex.x || rex.b || rex.force_rex {
            output.push(create_rex_byte(w, rex.r, rex.x, rex.b));
        }
    }
}

pub(super) fn encode_imm_bytes(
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
        (OperandSize::Bit128, _) => Err(out_of_range()),
    }
}

pub(super) fn push_mem_prefixes(
    output: &mut Vec<u8>,
    arch: Arch,
    reg: ModRmReg,
    rex_w: RexW,
    mem: Memory,
) {
    if arch == Arch::X86_64 {
        let is_addr32 = match mem.base {
            MemoryBase::Reg(base_reg) => base_reg.size == OperandSize::Bit32,
            MemoryBase::IndexBase(_, index, base, _) => {
                base.is_some_and(|r| r.size == OperandSize::Bit32)
                    || index.is_some_and(|r| r.size == OperandSize::Bit32)
            }
            MemoryBase::Addr32(_) | MemoryBase::RipRelative(_) => false,
        };
        if is_addr32 {
            // Address size override prefix enables 32bit base/index pointers like [eax] in 64bit mode.
            output.push(0x67);
        }
    }

    let (x, b) = match mem.base {
        MemoryBase::Reg(base_reg) => (false, (base_reg.id & 0b1000) != 0),
        MemoryBase::Addr32(_) | MemoryBase::RipRelative(_) => (false, false),
        MemoryBase::IndexBase(_, index, base, _) => (
            index.is_some_and(|r| (r.id & 0b1000) != 0),
            base.is_some_and(|r| (r.id & 0b1000) != 0),
        ),
    };
    push_prefix_and_rex(
        output,
        arch,
        mem.size,
        RexConfig {
            w: rex_w,
            r: reg.field_bits() & 0b1000 != 0,
            x,
            b,
            force_rex: reg.requires_rex(),
        },
    );
}

pub(super) fn emit_modrm_mem(output: &mut Vec<u8>, arch: Arch, reg: ModRmReg, mem: Memory) {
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
            let low_bits = memory_base_reg.id & 0b111;
            if low_bits == 4 {
                // Mod::Memory + rm=4 is SIB byte mode.
                output.push(create_modrm_byte(Mod::Memory, reg_field, MODRM_RM_SIB));
                output.push(create_sib_byte(SibScale::Scale1, SIB_NO_INDEX, low_bits));
            } else if low_bits == 5 {
                // Mod::Memory + rm=5 is RIP relative (x86_64) or disp32 (x86), so encode [EBP/RBP/R13] as [reg + 0].
                output.push(create_modrm_byte(
                    Mod::MemoryDisp8,
                    reg_field,
                    MODRM_X64_RM_RIP_RELATIVE,
                ));
                output.push(0x00);
            } else {
                // Normal case, CPU will just dereference the register
                output.push(create_modrm_byte(Mod::Memory, reg_field, low_bits));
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
                Arch::X86 => {
                    // in 32bit rm=5 means read next 4 bytes directly
                    output.push(create_modrm_byte(Mod::Memory, reg_field, MODRM_X86_RM_DISP32));
                }
            }
            output.extend_from_slice(&addr.to_le_bytes());
        }
        MemoryBase::RipRelative(disp) => {
            output.push(create_modrm_byte(Mod::Memory, reg_field, MODRM_X64_RM_RIP_RELATIVE));
            output.extend_from_slice(&disp.to_le_bytes());
        }
        MemoryBase::IndexBase(scale, index, base, disp) => {
            let sib_index = index.map_or(SIB_NO_INDEX, |r| r.id & 0b111);

            match base {
                None => {
                    // Without a base register, mod=00 + sib.base=5 ALWAYS reads a 4 byte disp32.
                    output.push(create_modrm_byte(Mod::Memory, reg_field, MODRM_RM_SIB));
                    output.push(create_sib_byte(scale, sib_index, SIB_NO_BASE_DISP32));
                    output.extend_from_slice(&disp.unwrap_or(0).to_le_bytes());
                }
                Some(base_reg) => {
                    let sib_base = base_reg.id & 0b111;
                    match disp {
                        None if sib_base == 5 => {
                            // mod=0b00 + sib.base=5 means no base + disp32, so we bump it to Mod::MemoryDisp8 and.
                            // provide disp as 0
                            output.push(create_modrm_byte(
                                Mod::MemoryDisp8,
                                reg_field,
                                MODRM_RM_SIB,
                            ));
                            output.push(create_sib_byte(scale, sib_index, sib_base));
                            output.push(0x00);
                        }
                        None => {
                            output.push(create_modrm_byte(Mod::Memory, reg_field, MODRM_RM_SIB));
                            output.push(create_sib_byte(scale, sib_index, sib_base));
                        }
                        // if disp is Some, then we do not worry about sib.base=5 because mod will not equal 0b00
                        Some(d) if i8::try_from(d).is_ok() => {
                            output.push(create_modrm_byte(
                                Mod::MemoryDisp8,
                                reg_field,
                                MODRM_RM_SIB,
                            ));
                            output.push(create_sib_byte(scale, sib_index, sib_base));
                            output.push((d as i8) as u8);
                        }
                        Some(d) => {
                            output.push(create_modrm_byte(
                                Mod::MemoryDisp32,
                                reg_field,
                                MODRM_RM_SIB,
                            ));
                            output.push(create_sib_byte(scale, sib_index, sib_base));
                            output.extend_from_slice(&d.to_le_bytes());
                        }
                    }
                }
            }
        }
    }
}

pub(super) fn encode_mem_opcode(
    output: &mut Vec<u8>,
    arch: Arch,
    opcode: u8,
    reg: ModRmReg,
    rex_w: RexW,
    mem: Memory,
) {
    push_mem_prefixes(output, arch, reg, rex_w, mem);
    output.push(opcode);
    emit_modrm_mem(output, arch, reg, mem);
}

pub(super) fn encode_reg_reg(
    arch: Arch,
    opcode_8: u8,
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
    output.push(pick_sized_opcode(opcode_8, opcode, dst.size));
    output.push(create_modrm_byte(Mod::Register, src.id, dst.id));
    Ok(output)
}

pub(super) fn encode_mem_reg(
    arch: Arch,
    opcode_8: u8,
    opcode: u8,
    dst: Memory,
    src: Register,
) -> Result<Vec<u8>, AsmError> {
    if dst.size != src.size {
        return Err(AsmError::SizeMismatch { dst: dst.size, src: src.size });
    }
    let mut output = Vec::new();
    encode_mem_opcode(
        &mut output,
        arch,
        pick_sized_opcode(opcode_8, opcode, dst.size),
        ModRmReg::Reg(src),
        RexW::Auto,
        dst,
    );
    Ok(output)
}

pub(super) fn encode_reg_mem(
    arch: Arch,
    opcode_8: u8,
    opcode: u8,
    dst: Register,
    src: Memory,
) -> Result<Vec<u8>, AsmError> {
    if dst.size != src.size {
        return Err(AsmError::SizeMismatch { dst: dst.size, src: src.size });
    }
    let mut output = Vec::new();
    encode_mem_opcode(
        &mut output,
        arch,
        pick_sized_opcode(opcode_8, opcode, dst.size),
        ModRmReg::Reg(dst),
        RexW::Auto,
        src,
    );
    Ok(output)
}

pub(super) fn encode_modrm_reg_imm(
    arch: Arch,
    opcode_8: u8,
    opcode: u8,
    op_ext: u8,
    dst: Register,
    imm: Immediate,
) -> Result<Vec<u8>, AsmError> {
    let imm_bytes = encode_imm_bytes(dst.size, imm, false)?;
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
    output.push(pick_sized_opcode(opcode_8, opcode, dst.size));
    output.push(create_modrm_byte(Mod::Register, op_ext, dst.id));
    output.extend_from_slice(&imm_bytes);
    Ok(output)
}

pub(super) fn encode_modrm_mem_imm(
    arch: Arch,
    opcode_8: u8,
    opcode: u8,
    op_ext: u8,
    dst: Memory,
    imm: Immediate,
) -> Result<Vec<u8>, AsmError> {
    let imm_bytes = encode_imm_bytes(dst.size, imm, false)?;
    let mut output = Vec::new();
    encode_mem_opcode(
        &mut output,
        arch,
        pick_sized_opcode(opcode_8, opcode, dst.size),
        ModRmReg::OpcodeExt(op_ext),
        RexW::Auto,
        dst,
    );
    output.extend_from_slice(&imm_bytes);
    Ok(output)
}
