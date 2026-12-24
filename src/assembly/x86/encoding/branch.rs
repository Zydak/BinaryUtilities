use super::{
    Mod, ModRmReg, RexConfig, RexW, create_modrm_byte, encode_mem_opcode, push_prefix_and_rex,
    validate_operand_for_arch,
};
use crate::assembly::x86::operands::{Arch, AsmError, Condition, JumpOffset, Operand};
use crate::assembly::x86::registers::OperandSize;

fn validate_branch_size(
    arch: Arch,
    operand: Operand,
    operand_size: OperandSize,
) -> Result<(), AsmError> {
    match (arch, operand_size) {
        (Arch::X86_64, OperandSize::Bit64) | (Arch::X86, OperandSize::Bit32) => Ok(()),
        (_, OperandSize::Bit32 | OperandSize::Bit64) => {
            Err(AsmError::UnsupportedInMode { arch, operand })
        }
        _ => Err(AsmError::UnsupportedOperand { operand }),
    }
}

#[derive(PartialEq, Eq, Debug)]
pub(in crate::assembly::x86) enum BranchType {
    Jump,
    Call,
}

// indirect jmp vs call are literally the same, the only thing that changes is ModRM reg is 4 for jmp and 2 for call,
// so just merge these 2 into 1 function
pub(in crate::assembly::x86) fn encode_branch_indirect(
    arch: Arch,
    branch_type: BranchType,
    operand: impl Into<Operand>,
) -> Result<Vec<u8>, AsmError> {
    let operand = operand.into();
    validate_operand_for_arch(arch, operand)?;

    let is_jmp = branch_type == BranchType::Jump;
    let reg_field = if is_jmp { 4 } else { 2 };

    let mut output = Vec::new();
    match operand {
        Operand::Reg(reg) => {
            validate_branch_size(arch, operand, reg.size)?;
            push_prefix_and_rex(
                &mut output,
                arch,
                reg.size,
                RexConfig {
                    w: RexW::Suppress,
                    r: false,
                    b: reg.id & 0b1000 != 0,
                    force_rex: false,
                },
            );
            output.push(0xFF);
            output.push(create_modrm_byte(Mod::Register, reg_field, reg.id));
        }
        Operand::Mem(mem) => {
            validate_branch_size(arch, operand, mem.size)?;
            encode_mem_opcode(
                &mut output,
                arch,
                0xFF,
                ModRmReg::OpcodeExt(reg_field),
                RexW::Suppress,
                mem,
            );
        }
        _ => return Err(AsmError::UnsupportedOperand { operand }),
    }

    Ok(output)
}

// Relative jmp vs call is also different by just 1 opcode, so also merge these two into a generic encode_branch_rel
pub(in crate::assembly::x86) fn encode_branch_rel(
    branch_type: BranchType,
    offset: JumpOffset,
) -> Result<Vec<u8>, AsmError> {
    match (offset, branch_type) {
        (JumpOffset::Rel8(rel8), BranchType::Jump) => return Ok(vec![0xEB, rel8 as u8]),
        (JumpOffset::Rel8(_), BranchType::Call) => {
            return Err(AsmError::NonExistantInstruction {
                message: "Call Rel8 doesn't exist in x86".into(),
            });
        }
        (JumpOffset::Rel32(rel32), BranchType::Jump) => {
            let mut output = Vec::with_capacity(5);
            output.push(0xE9);
            output.extend_from_slice(&rel32.to_le_bytes());
            return Ok(output);
        }
        (JumpOffset::Rel32(rel32), BranchType::Call) => {
            let mut output = Vec::with_capacity(5);
            output.push(0xE8);
            output.extend_from_slice(&rel32.to_le_bytes());
            return Ok(output);
        }
    };
}

pub(in crate::assembly::x86) fn encode_jcc(condition: Condition, offset: JumpOffset) -> Vec<u8> {
    let cc = condition as u8;
    match offset {
        JumpOffset::Rel8(rel8) => vec![0x70 + cc, rel8 as u8],
        JumpOffset::Rel32(rel32) => {
            let mut output = Vec::with_capacity(6);
            output.extend_from_slice(&[0x0F, 0x80 + cc]);
            output.extend_from_slice(&rel32.to_le_bytes());
            output
        }
    }
}
