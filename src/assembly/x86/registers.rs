use super::operands::Operand;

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
pub enum RegXmm {
    XMM0 = 0,
    XMM1,
    XMM2,
    XMM3,
    XMM4,
    XMM5,
    XMM6,
    XMM7,
    XMM8,
    XMM9,
    XMM10,
    XMM11,
    XMM12,
    XMM13,
    XMM14,
    XMM15,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperandSize {
    Bit8,
    Bit16,
    Bit32,
    Bit64,
    Bit128,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Register {
    pub(super) id: u8,
    pub(super) size: OperandSize,
}

impl Register {
    // If the register is 8bit and it's either SPL, BPL, SIL, DIL, it always requires REX, otherwise it turns
    // into AH, CH, DH or BH respectively
    pub(super) fn requires_rex(self) -> bool {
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
    RegXmm => OperandSize::Bit128,
);
