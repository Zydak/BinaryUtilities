use super::alu::{AluOperation, encode_alu};
use super::mov::encode_movups;
use super::{
    ModRmReg, RexConfig, RexW, encode_imm_bytes, encode_mem_opcode, push_prefix_and_rex,
    validate_operand_for_arch,
};
use crate::assembly::x86::operands::{Arch, AsmError, Immediate, Memory, Operand};
use crate::assembly::x86::registers::{OperandSize, Reg32, Reg64, Register};

fn validate_stack_size(arch: Arch, operand: Operand, size: OperandSize) -> Result<(), AsmError> {
    match (arch, size) {
        (Arch::X86_64, OperandSize::Bit64 | OperandSize::Bit16) => Ok(()),
        (Arch::X86, OperandSize::Bit32 | OperandSize::Bit16) => Ok(()),
        (Arch::X86_64, OperandSize::Bit32) => Err(AsmError::UnsupportedInMode { arch, operand }),
        _ => Err(AsmError::UnsupportedOperand { operand }),
    }
}

fn stack_pointer(arch: Arch) -> Register {
    match arch {
        Arch::X86_64 => Reg64::RSP.into(),
        Arch::X86 => Reg32::ESP.into(),
    }
}

pub(in crate::assembly::x86) fn encode_push(
    arch: Arch,
    operand: impl Into<Operand>,
) -> Result<Vec<u8>, AsmError> {
    let operand = operand.into();
    validate_operand_for_arch(arch, operand)?;

    match operand {
        Operand::Reg(reg) if reg.size == OperandSize::Bit128 => {
            let sp = stack_pointer(arch);
            let mut output = encode_alu(arch, AluOperation::Sub, sp, Immediate::Unsigned(16))?;
            output.extend_from_slice(&encode_movups(
                arch,
                Memory::reg(sp, OperandSize::Bit128),
                reg,
            )?);
            Ok(output)
        }
        Operand::Reg(reg) => {
            validate_stack_size(arch, operand, reg.size)?;
            let mut output = Vec::new();
            push_prefix_and_rex(
                &mut output,
                arch,
                reg.size,
                RexConfig { w: RexW::Suppress, b: (reg.id & 0b1000) != 0, ..Default::default() },
            );
            output.push(0x50 + (reg.id & 0b111));
            Ok(output)
        }
        Operand::Mem(mem) => {
            validate_stack_size(arch, operand, mem.size)?;
            let mut output = Vec::new();
            encode_mem_opcode(&mut output, arch, 0xFF, ModRmReg::OpcodeExt(6), RexW::Suppress, mem);
            Ok(output)
        }
        Operand::Imm(imm) => {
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
            let imm_bytes = encode_imm_bytes(target_size, imm, false)?;
            let mut output = Vec::with_capacity(5);
            output.push(0x68);
            output.extend_from_slice(&imm_bytes);
            Ok(output)
        }
    }
}

pub(in crate::assembly::x86) fn encode_pop(
    arch: Arch,
    operand: impl Into<Operand>,
) -> Result<Vec<u8>, AsmError> {
    let operand = operand.into();
    validate_operand_for_arch(arch, operand)?;

    match operand {
        Operand::Reg(reg) if reg.size == OperandSize::Bit128 => {
            let sp = stack_pointer(arch);
            let mut output = encode_movups(arch, reg, Memory::reg(sp, OperandSize::Bit128))?;
            output.extend_from_slice(&encode_alu(
                arch,
                AluOperation::Add,
                sp,
                Immediate::Unsigned(16),
            )?);
            Ok(output)
        }
        Operand::Reg(reg) => {
            validate_stack_size(arch, operand, reg.size)?;
            let mut output = Vec::new();
            push_prefix_and_rex(
                &mut output,
                arch,
                reg.size,
                RexConfig { w: RexW::Suppress, b: (reg.id & 0b1000) != 0, ..Default::default() },
            );
            output.push(0x58 + (reg.id & 0b111));
            Ok(output)
        }
        Operand::Mem(mem) => {
            validate_stack_size(arch, operand, mem.size)?;
            let mut output = Vec::new();
            encode_mem_opcode(&mut output, arch, 0x8F, ModRmReg::OpcodeExt(0), RexW::Suppress, mem);
            Ok(output)
        }
        Operand::Imm(_) => Err(AsmError::UnsupportedOperand { operand }),
    }
}
