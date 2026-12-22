pub struct Assembler {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reg64 {
    RAX = 0,
    RCX,
    RDX,
    RBX,
    RSP,
    RBP,
    RSI,
    RDI,
    R8,
    R9,
    R10,
    R11,
    R12,
    R13,
    R14,
    R15,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reg32 {
    EAX = 0,
    ECX,
    EDX,
    EBX,
    ESP,
    EBP,
    ESI,
    EDI,
    R8D,
    R9D,
    R10D,
    R11D,
    R12D,
    R13D,
    R14D,
    R15D,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reg16 {
    AX = 0,
    CX,
    DX,
    BX,
    SP,
    BP,
    SI,
    DI,
    R8W,
    R9W,
    R10W,
    R11W,
    R12W,
    R13W,
    R14W,
    R15W,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reg8 {
    AL = 0,
    CL,
    DL,
    BL,
    SPL,
    BPL,
    SIL,
    DIL,
    R8B,
    R9B,
    R10B,
    R11B,
    R12B,
    R13B,
    R14B,
    R15B,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperandSize {
    Bit8,
    Bit16,
    Bit32,
    Bit64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Register {
    id: u8,
    size: OperandSize,
}

impl Register {
    // If the register is 8it and it's either RSP, RBP, RSI, RDI it always requires REX for some dumbass reason
    fn requires_rex(self) -> bool {
        self.size == OperandSize::Bit8 && (4..=7).contains(&self.id)
    }
}

macro_rules! impl_reg_from {
    ($($reg_ty:ty => $size:expr),+ $(,)?) => {
        $(
            impl From<$reg_ty> for Register {
                fn from(reg: $reg_ty) -> Self {
                    Self {
                        id: reg as u8,
                        size: $size,
                    }
                }
            }

            impl From<$reg_ty> for Operand {
                fn from(reg: $reg_ty) -> Self {
                    Operand::Reg(reg.into())
                }
            }
        )+
    };
}

impl_reg_from!(
    Reg64 => OperandSize::Bit64,
    Reg32 => OperandSize::Bit32,
    Reg16 => OperandSize::Bit16,
    Reg8 => OperandSize::Bit8,
);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Immediate {
    value: u64,
}

impl From<u64> for Immediate {
    fn from(value: u64) -> Self {
        Self { value }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryBase {
    Reg(Reg64),
    Addr32(u32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Memory {
    base: MemoryBase,
    size: OperandSize,
}

impl Memory {
    pub fn reg(base: Reg64, size: OperandSize) -> Self {
        Self { base: MemoryBase::Reg(base), size }
    }

    pub fn addr(addr: u32, size: OperandSize) -> Self {
        Self { base: MemoryBase::Addr32(addr), size }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operand {
    Reg(Register),
    Imm(Immediate),
    Mem(Memory),
}

impl From<Register> for Operand {
    fn from(reg: Register) -> Self {
        return Operand::Reg(reg);
    }
}

impl From<Immediate> for Operand {
    fn from(imm: Immediate) -> Self {
        Operand::Imm(imm)
    }
}

impl From<u64> for Operand {
    fn from(value: u64) -> Self {
        Operand::Imm(value.into())
    }
}

impl From<Memory> for Operand {
    fn from(mem: Memory) -> Self {
        Operand::Mem(mem)
    }
}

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

#[derive(Debug, PartialEq, Eq)]
pub enum AsmError {
    SizeMismatch { dst: OperandSize, src: OperandSize },
    ImmediateOutOfRange { size: OperandSize, value: u64 },
    UnsupportedOperands { dst: Operand, src: Operand },
}

impl Assembler {
    fn create_rex_byte(w: bool, r: bool, x: bool, b: bool) -> u8 {
        return 0b01000000 | ((w as u8) << 3) | ((r as u8) << 2) | ((x as u8) << 1) | (b as u8);
    }

    fn create_modrm_byte(mode: Mod, register: u8, register_memory: u8) -> u8 {
        return (((mode as u8) & 0b11) << 6) | ((register & 0b111) << 3) | (register_memory & 0b111);
    }

    fn create_sib_byte(scale: SibScale, index: u8, base: u8) -> u8 {
        return (((scale as u8) & 0b11) << 6) | ((index & 0b111) << 3) | (base & 0b111);
    }

    fn encode_reg_reg(opcode: u8, dst: Register, src: Register) -> Result<Vec<u8>, AsmError> {
        let mut output = Vec::new();
        if dst.size != src.size {
            return Err(AsmError::SizeMismatch { dst: dst.size, src: src.size });
        }

        if dst.size == OperandSize::Bit16 {
            output.push(0x66); // 16 bit prefix
        }

        let w = dst.size == OperandSize::Bit64;
        let r = (src.id & 0b1000) != 0;
        let x = false;
        let b = (dst.id & 0b1000) != 0;
        if w || r || b || dst.requires_rex() || src.requires_rex() {
            output.push(Assembler::create_rex_byte(w, r, x, b));
        }
        output.push(opcode);
        output.push(Assembler::create_modrm_byte(Mod::Register, src.id, dst.id));

        return Ok(output);
    }

    // mov reg <- immediate has a special encoding, it's base opcode + reg_id instead of modrm byte, all other instructions use modrm
    fn encode_mov_reg_imm(dst: Register, imm: Immediate) -> Result<Vec<u8>, AsmError> {
        let mut output = Vec::new();

        if dst.size == OperandSize::Bit16 {
            output.push(0x66);
        }

        let w = dst.size == OperandSize::Bit64;
        let b = (dst.id & 0b1000) != 0;
        if w || b || dst.requires_rex() {
            output.push(Assembler::create_rex_byte(w, false, false, b));
        }

        let base_opcode = if dst.size == OperandSize::Bit8 { 0xB0 } else { 0xB8 };
        output.push(base_opcode + (dst.id & 0b111));

        match dst.size {
            OperandSize::Bit8 => {
                if imm.value > u8::MAX as u64 {
                    return Err(AsmError::ImmediateOutOfRange { size: dst.size, value: imm.value });
                }
                output.push(imm.value as u8);
            }
            OperandSize::Bit16 => {
                if imm.value > u16::MAX as u64 {
                    return Err(AsmError::ImmediateOutOfRange { size: dst.size, value: imm.value });
                }
                output.extend_from_slice(&(imm.value as u16).to_le_bytes());
            }
            OperandSize::Bit32 => {
                if imm.value > u32::MAX as u64 {
                    return Err(AsmError::ImmediateOutOfRange { size: dst.size, value: imm.value });
                }
                output.extend_from_slice(&(imm.value as u32).to_le_bytes());
            }
            OperandSize::Bit64 => {
                output.extend_from_slice(&imm.value.to_le_bytes());
            }
        }

        Ok(output)
    }

    fn encode_mem_opcode(opcode: u8, size: OperandSize, reg_field: u8, mem: Memory) -> Vec<u8> {
        let mut output = Vec::new();

        if size == OperandSize::Bit16 {
            output.push(0x66);
        }

        let r = reg_field & 0b1000 != 0;
        let w = size == OperandSize::Bit64;
        let b = match mem.base {
            MemoryBase::Reg(base_reg) => (base_reg as u8 & 0b1000) != 0,
            MemoryBase::Addr32(_) => false,
        };
        let reg_needs_rex = size == OperandSize::Bit8 && (4..=7).contains(&reg_field);
        if w || r || b || reg_needs_rex {
            output.push(Assembler::create_rex_byte(w, r, false, b));
        }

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
                    output.push(Assembler::create_modrm_byte(Mod::Memory, reg_field, MODRM_RM_SIB));
                    output.push(Assembler::create_sib_byte(SibScale::Scale1, SIB_NO_INDEX, memory_reg_low_bits));
                } else if memory_reg_low_bits == 5 {
                    // Mod::Memory + rm=5 is RIP relative mode, encode [RBP]/[R13] as [reg + 0].
                    output.push(Assembler::create_modrm_byte(Mod::MemoryDisp8, reg_field, MODRM_RM_RIP_REL));
                    output.push(0x00);
                } else {
                    // Normal case, CPU will just dereference the register
                    output.push(Assembler::create_modrm_byte(Mod::Memory, reg_field, memory_reg_low_bits));
                }
            }
            // Here there is no register at all, so put 4 into the RM and set mod to Memory, this way CPU reads
            // the SIB byte, then inside the SIB byte, set base register to 5 (RBP/R13), this tells the
            // CPU: "There is no register, it's 4 byte immediate address, dereference that"
            MemoryBase::Addr32(addr) => {
                // Absolute 32-bit address uses ModR/M rm=4 + SIB(no index, disp32) + disp32.
                output.push(Assembler::create_modrm_byte(Mod::Memory, reg_field, MODRM_RM_SIB));
                output.push(Assembler::create_sib_byte(SibScale::Scale1, SIB_NO_INDEX, SIB_NO_BASE_DISP32));
                output.extend_from_slice(&addr.to_le_bytes());
            }
        }

        return output;
    }

    fn encode_mov_mem_imm(dst: Memory, imm: Immediate) -> Result<Vec<u8>, AsmError> {
        let imm_bytes: Vec<u8> = match dst.size {
            OperandSize::Bit8 => {
                if imm.value > u8::MAX as u64 {
                    return Err(AsmError::ImmediateOutOfRange { size: dst.size, value: imm.value });
                }
                vec![imm.value as u8]
            }
            OperandSize::Bit16 => {
                if imm.value > u16::MAX as u64 {
                    return Err(AsmError::ImmediateOutOfRange { size: dst.size, value: imm.value });
                }
                (imm.value as u16).to_le_bytes().to_vec()
            }
            OperandSize::Bit32 => {
                if imm.value > u32::MAX as u64 {
                    return Err(AsmError::ImmediateOutOfRange { size: dst.size, value: imm.value });
                }
                (imm.value as u32).to_le_bytes().to_vec()
            }
            OperandSize::Bit64 => {
                let Ok(signed) = i32::try_from(imm.value as i64) else {
                    return Err(AsmError::ImmediateOutOfRange { size: dst.size, value: imm.value });
                };
                signed.to_le_bytes().to_vec()
            }
        };

        let opcode = if dst.size == OperandSize::Bit8 { 0xC6 } else { 0xC7 };
        let mut output = Assembler::encode_mem_opcode(opcode, dst.size, 0, dst);
        output.extend_from_slice(&imm_bytes);
        Ok(output)
    }

    pub fn mov_bytes(dst: impl Into<Operand>, src: impl Into<Operand>) -> Result<Vec<u8>, AsmError> {
        let dst = dst.into();
        let src = src.into();

        let output = match (dst, src) {
            (Operand::Reg(dst_reg), Operand::Reg(src_reg)) => {
                let opcode = if dst_reg.size == OperandSize::Bit8 { 0x88 } else { 0x89 };

                Assembler::encode_reg_reg(opcode, dst_reg, src_reg)?
            }
            (Operand::Reg(dst_reg), Operand::Imm(imm)) => Assembler::encode_mov_reg_imm(dst_reg, imm)?,
            (Operand::Mem(dst_mem), Operand::Reg(src_reg)) => {
                if dst_mem.size != src_reg.size {
                    return Err(AsmError::SizeMismatch { dst: dst_mem.size, src: src_reg.size });
                }

                // r/m <- reg
                let opcode = if dst_mem.size == OperandSize::Bit8 { 0x88 } else { 0x89 };
                Assembler::encode_mem_opcode(opcode, dst_mem.size, src_reg.id, dst_mem)
            }
            (Operand::Reg(dst_reg), Operand::Mem(src_mem)) => {
                if dst_reg.size != src_mem.size {
                    return Err(AsmError::SizeMismatch { dst: dst_reg.size, src: src_mem.size });
                }
                // reg <- r/m
                let opcode = if dst_reg.size == OperandSize::Bit8 { 0x8A } else { 0x8B };
                Assembler::encode_mem_opcode(opcode, dst_reg.size, dst_reg.id, src_mem)
            }
            (Operand::Mem(dst_mem), Operand::Imm(imm)) => Assembler::encode_mov_mem_imm(dst_mem, imm)?,
            (op1, op2) => {
                return Err(AsmError::UnsupportedOperands { dst: op1, src: op2 });
            }
        };

        return Ok(output);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_mov() {
            assert_eq!(Assembler::mov_bytes(Reg64::RAX, Reg64::RBX).unwrap(), [0x48, 0x89, 0xD8]);
        }

        #[test]
        fn test_mov_imm() {
            assert_eq!(Assembler::mov_bytes(Reg64::RAX, 0x111).unwrap(), [0x48, 0xB8, 0x11, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]);
            assert_eq!(Assembler::mov_bytes(Reg64::R12, 0x1122334455667788).unwrap(), [0x49, 0xBC, 0x88, 0x77, 0x66, 0x55, 0x44, 0x33, 0x22, 0x11]);
            assert_eq!(Assembler::mov_bytes(Reg32::EAX, 0x12345678).unwrap(), [0xB8, 0x78, 0x56, 0x34, 0x12]);
            assert_eq!(Assembler::mov_bytes(Reg8::AL, 0x100), Err(AsmError::ImmediateOutOfRange { size: OperandSize::Bit8, value: 0x100 }));
        }

        #[test]
        fn test_mov_lower_regs() {
            assert_eq!(Assembler::mov_bytes(Reg32::EAX, Reg32::EBX).unwrap(), [0x89, 0xD8]);
            assert_eq!(Assembler::mov_bytes(Reg32::R8D, Reg32::EAX).unwrap(), [0x41, 0x89, 0xC0]);
            assert_eq!(Assembler::mov_bytes(Reg16::AX, Reg16::BX).unwrap(), [0x66, 0x89, 0xD8]);
            assert_eq!(Assembler::mov_bytes(Reg16::R8W, 0x1234).unwrap(), [0x66, 0x41, 0xB8, 0x34, 0x12]);
            assert_eq!(Assembler::mov_bytes(Reg8::AL, Reg8::BL).unwrap(), [0x88, 0xD8]);
            assert_eq!(Assembler::mov_bytes(Reg8::SIL, Reg8::AL).unwrap(), [0x40, 0x88, 0xC6]);
            assert_eq!(Assembler::mov_bytes(Reg8::SPL, 0x12).unwrap(), [0x40, 0xB4, 0x12]);
            assert_eq!(Assembler::mov_bytes(Reg8::SIL, Memory::reg(Reg64::RAX, OperandSize::Bit8)).unwrap(), [0x40, 0x8A, 0x30]);
            assert_eq!(Assembler::mov_bytes(Reg8::AL, Memory::reg(Reg64::RSP, OperandSize::Bit8)).unwrap(), [0x8A, 0x04, 0x24]);
            assert_eq!(Assembler::mov_bytes(Reg8::R8B, Reg8::SIL).unwrap(), [0x41, 0x88, 0xF0]);
            assert_eq!(
                Assembler::mov_bytes(Reg64::RAX, Reg32::EBX),
                Err(AsmError::SizeMismatch {
                    dst: OperandSize::Bit64,
                    src: OperandSize::Bit32
                })
            );
        }

        #[test]
        fn test_mov_mem() {
            assert_eq!(Assembler::mov_bytes(Memory::reg(Reg64::RAX, OperandSize::Bit64), Reg64::RBX).unwrap(), [0x48, 0x89, 0x18]);
            assert_eq!(Assembler::mov_bytes(Reg64::RAX, Memory::reg(Reg64::RBX, OperandSize::Bit64)).unwrap(), [0x48, 0x8B, 0x03]);
            assert_eq!(Assembler::mov_bytes(Memory::reg(Reg64::RSP, OperandSize::Bit64), Reg64::RAX).unwrap(), [0x48, 0x89, 0x04, 0x24]);
            assert_eq!(Assembler::mov_bytes(Reg64::RAX, Memory::reg(Reg64::R12, OperandSize::Bit64)).unwrap(), [0x49, 0x8B, 0x04, 0x24]);
            assert_eq!(Assembler::mov_bytes(Memory::reg(Reg64::RBP, OperandSize::Bit64), Reg64::RAX).unwrap(), [0x48, 0x89, 0x45, 0x00]);
            assert_eq!(Assembler::mov_bytes(Reg64::RAX, Memory::reg(Reg64::R13, OperandSize::Bit64)).unwrap(), [0x49, 0x8B, 0x45, 0x00]);
            assert_eq!(Assembler::mov_bytes(Memory::addr(0x401000, OperandSize::Bit64), Reg64::RAX).unwrap(), [0x48, 0x89, 0x04, 0x25, 0x00, 0x10, 0x40, 0x00]);
            assert_eq!(Assembler::mov_bytes(Reg64::RAX, Memory::addr(0x401000, OperandSize::Bit64)).unwrap(), [0x48, 0x8B, 0x04, 0x25, 0x00, 0x10, 0x40, 0x00]);
            assert_eq!(Assembler::mov_bytes(Memory::reg(Reg64::RAX, OperandSize::Bit64), 0x1).unwrap(), [0x48, 0xC7, 0x00, 0x01, 0x00, 0x00, 0x00]);
            assert_eq!(Assembler::mov_bytes(Memory::addr(0x401000, OperandSize::Bit32), 0x1).unwrap(), [0xC7, 0x04, 0x25, 0x00, 0x10, 0x40, 0x00, 0x01, 0x00, 0x00, 0x00]);
            assert_eq!(
                Assembler::mov_bytes(Memory::reg(Reg64::RAX, OperandSize::Bit64), 0x1_0000_0000),
                Err(AsmError::ImmediateOutOfRange {
                    size: OperandSize::Bit64,
                    value: 0x1_0000_0000
                })
            );
            assert_eq!(
                Assembler::mov_bytes(Memory::reg(Reg64::RAX, OperandSize::Bit64), Memory::reg(Reg64::RBX, OperandSize::Bit64)),
                Err(AsmError::UnsupportedOperands {
                    dst: Operand::Mem(Memory::reg(Reg64::RAX, OperandSize::Bit64)),
                    src: Operand::Mem(Memory::reg(Reg64::RBX, OperandSize::Bit64))
                })
            );
        }
    }
}
