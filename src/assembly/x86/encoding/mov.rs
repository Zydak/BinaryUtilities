use super::{
    Mod, ModRmReg, RexConfig, RexW, create_modrm_byte, emit_modrm_mem, encode_imm_bytes,
    encode_mem_reg, encode_modrm_mem_imm, encode_reg_mem, encode_reg_reg, pick_sized_opcode,
    push_mem_prefixes, push_prefix_and_rex, validate_operand_for_arch, validate_operands,
};
use crate::assembly::x86::operands::{Arch, AsmError, Immediate, Memory, Operand};
use crate::assembly::x86::registers::{OperandSize, Register};

fn encode_mov_reg_imm(arch: Arch, dst: Register, imm: Immediate) -> Result<Vec<u8>, AsmError> {
    let imm_bytes = encode_imm_bytes(dst.size, imm, true)?;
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
    let opcode_base = pick_sized_opcode(0xB0, 0xB8, dst.size);
    output.push(opcode_base + (dst.id & 0b111));
    output.extend_from_slice(&imm_bytes);
    Ok(output)
}

pub(in crate::assembly::x86) fn encode_mov(
    arch: Arch,
    dst: impl Into<Operand>,
    src: impl Into<Operand>,
) -> Result<Vec<u8>, AsmError> {
    let (dst, src) = validate_operands(arch, dst, src)?;

    match (dst, src) {
        (Operand::Reg(dst_reg), Operand::Reg(src_reg)) => {
            encode_reg_reg(arch, 0x88, 0x89, dst_reg, src_reg)
        }
        (Operand::Reg(dst_reg), Operand::Imm(imm)) => encode_mov_reg_imm(arch, dst_reg, imm),
        (Operand::Mem(dst_mem), Operand::Reg(src_reg)) => {
            encode_mem_reg(arch, 0x88, 0x89, dst_mem, src_reg)
        }
        (Operand::Reg(dst_reg), Operand::Mem(src_mem)) => {
            encode_reg_mem(arch, 0x8A, 0x8B, dst_reg, src_mem)
        }
        (Operand::Mem(dst_mem), Operand::Imm(imm)) => {
            encode_modrm_mem_imm(arch, 0xC6, 0xC7, 0, dst_mem, imm)
        }
        (op1, op2) => Err(AsmError::UnsupportedOperands { dst: op1, src: op2 }),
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

pub(in crate::assembly::x86) fn encode_movups(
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
                    ..Default::default()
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
