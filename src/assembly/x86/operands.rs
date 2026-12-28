use super::registers::{OperandSize, Register};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arch {
    X86,
    X86_64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SibScale {
    Scale1 = 0b00,
    Scale2 = 0b01,
    Scale4 = 0b10,
    Scale8 = 0b11,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Condition {
    Overflow = 0x0,
    NotOverflow = 0x1,
    Below = 0x2,
    AboveOrEqual = 0x3,
    Equal = 0x4,
    NotEqual = 0x5,
    BelowOrEqual = 0x6,
    Above = 0x7,
    Sign = 0x8,
    NotSign = 0x9,
    Parity = 0xA,
    NotParity = 0xB,
    Less = 0xC,
    GreaterOrEqual = 0xD,
    LessOrEqual = 0xE,
    Greater = 0xF,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JumpOffset {
    Rel8(i8),
    Rel32(i32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Immediate {
    Signed(i64),
    Unsigned(u64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryBase {
    Reg(Register),
    Addr32(u32),
    RipRelative(i32),
    IndexBase(SibScale, Option<Register>, Option<Register>, Option<i32>), // scale, index, base, displacement
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Memory {
    pub(super) base: MemoryBase,
    pub(super) size: OperandSize,
}

impl Memory {
    pub fn reg(base: impl Into<Register>, size: OperandSize) -> Self {
        Self { base: MemoryBase::Reg(base.into()), size }
    }

    pub fn addr(addr: u32, size: OperandSize) -> Self {
        Self { base: MemoryBase::Addr32(addr), size }
    }

    pub fn rip_rel(disp: i32, size: OperandSize) -> Self {
        Self { base: MemoryBase::RipRelative(disp), size }
    }

    pub fn sib(
        scale: SibScale,
        index: Option<Register>,
        base: Option<Register>,
        disp: Option<i32>,
        size: OperandSize,
    ) -> Self {
        Self { base: MemoryBase::IndexBase(scale, index, base, disp), size }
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
        Operand::Reg(reg)
    }
}

impl From<Immediate> for Operand {
    fn from(imm: Immediate) -> Self {
        Operand::Imm(imm)
    }
}

impl From<Memory> for Operand {
    fn from(mem: Memory) -> Self {
        Operand::Mem(mem)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum AsmError {
    SizeMismatch { dst: OperandSize, src: OperandSize },
    ImmediateOutOfRange { size: OperandSize, value: Immediate },
    UnsupportedOperand { operand: Operand },
    UnsupportedOperands { dst: Operand, src: Operand },
    UnsupportedInMode { arch: Arch, operand: Operand },
    NonExistantInstruction { message: String },
}
