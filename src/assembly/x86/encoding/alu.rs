use super::{
    encode_mem_reg, encode_modrm_mem_imm, encode_modrm_reg_imm, encode_reg_mem, encode_reg_reg,
    validate_operands,
};
use crate::assembly::x86::operands::{Arch, AsmError, Operand};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(in crate::assembly::x86) enum AluOperation {
    Add = 0,
    Or = 1,
    Adc = 2,
    Sbb = 3,
    And = 4,
    Sub = 5,
    Xor = 6,
    Cmp = 7,
}

pub(in crate::assembly::x86) fn encode_alu(
    arch: Arch,
    op: AluOperation,
    dst: impl Into<Operand>,
    src: impl Into<Operand>,
) -> Result<Vec<u8>, AsmError> {
    let (dst, src) = validate_operands(arch, dst, src)?;
    let ext = op as u8;
    let base = ext * 8;

    match (dst, src) {
        (Operand::Reg(dst_reg), Operand::Reg(src_reg)) => {
            encode_reg_reg(arch, base, base + 1, dst_reg, src_reg)
        }
        (Operand::Reg(dst_reg), Operand::Imm(imm)) => {
            encode_modrm_reg_imm(arch, 0x80, 0x81, ext, dst_reg, imm)
        }
        (Operand::Mem(dst_mem), Operand::Reg(src_reg)) => {
            encode_mem_reg(arch, base, base + 1, dst_mem, src_reg)
        }
        (Operand::Reg(dst_reg), Operand::Mem(src_mem)) => {
            encode_reg_mem(arch, base + 2, base + 3, dst_reg, src_mem)
        }
        (Operand::Mem(dst_mem), Operand::Imm(imm)) => {
            encode_modrm_mem_imm(arch, 0x80, 0x81, ext, dst_mem, imm)
        }
        (op1, op2) => Err(AsmError::UnsupportedOperands { dst: op1, src: op2 }),
    }
}

pub(in crate::assembly::x86) fn encode_test(
    arch: Arch,
    dst: impl Into<Operand>,
    src: impl Into<Operand>,
) -> Result<Vec<u8>, AsmError> {
    let (dst, src) = validate_operands(arch, dst, src)?;

    match (dst, src) {
        (Operand::Reg(dst_reg), Operand::Reg(src_reg)) => {
            encode_reg_reg(arch, 0x84, 0x85, dst_reg, src_reg)
        }
        (Operand::Reg(dst_reg), Operand::Imm(imm)) => {
            encode_modrm_reg_imm(arch, 0xF6, 0xF7, 0, dst_reg, imm)
        }
        (Operand::Mem(dst_mem), Operand::Reg(src_reg)) => {
            encode_mem_reg(arch, 0x84, 0x85, dst_mem, src_reg)
        }
        (Operand::Reg(dst_reg), Operand::Mem(src_mem)) => {
            encode_reg_mem(arch, 0x84, 0x85, dst_reg, src_mem)
        }
        (Operand::Mem(dst_mem), Operand::Imm(imm)) => {
            encode_modrm_mem_imm(arch, 0xF6, 0xF7, 0, dst_mem, imm)
        }
        (op1, op2) => Err(AsmError::UnsupportedOperands { dst: op1, src: op2 }),
    }
}
