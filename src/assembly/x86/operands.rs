use super::registers::{OperandSize, Register};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arch {
    X86,
    X86_64,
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
}
