use super::encoding::alu::{AluOperation, encode_alu, encode_test};
use super::encoding::branch::{encode_branch_indirect, encode_branch_rel, encode_jcc};
use super::encoding::mov::{encode_mov, encode_movups};
use super::encoding::stack::{encode_pop, encode_push};
use super::operands::{Arch, AsmError, Condition, JumpOffset, Memory, Operand};
use super::registers::OperandSize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Assembler {
    arch: Arch,
}

macro_rules! impl_alu_methods {
    ($($fn_name:ident => $op:ident),+ $(,)?) => {
        $(
            pub fn $fn_name(
                &self,
                dst: impl Into<Operand>,
                src: impl Into<Operand>,
            ) -> Result<Vec<u8>, AsmError> {
                encode_alu(self.arch, AluOperation::$op, dst, src)
            }
        )+
    };
}

macro_rules! impl_jcc_methods {
    ($($fn_name:ident => $cond:ident),+ $(,)?) => {
        $(
            pub fn $fn_name(&self, offset: JumpOffset) -> Result<Vec<u8>, AsmError> {
                self.jcc_bytes(Condition::$cond, offset)
            }
        )+
    };
}

impl Assembler {
    pub fn new(arch: Arch) -> Self {
        Self { arch }
    }

    pub fn x86() -> Self {
        Self::new(Arch::X86)
    }

    pub fn x86_64() -> Self {
        Self::new(Arch::X86_64)
    }

    pub fn mov_bytes(
        &self,
        dst: impl Into<Operand>,
        src: impl Into<Operand>,
    ) -> Result<Vec<u8>, AsmError> {
        encode_mov(self.arch, dst, src)
    }

    pub fn movups_bytes(
        &self,
        dst: impl Into<Operand>,
        src: impl Into<Operand>,
    ) -> Result<Vec<u8>, AsmError> {
        encode_movups(self.arch, dst, src)
    }

    pub fn test_bytes(
        &self,
        dst: impl Into<Operand>,
        src: impl Into<Operand>,
    ) -> Result<Vec<u8>, AsmError> {
        encode_test(self.arch, dst, src)
    }

    pub fn nop_bytes(&self) -> Result<Vec<u8>, AsmError> {
        Ok(vec![0x90])
    }

    pub fn pushf_bytes(&self) -> Result<Vec<u8>, AsmError> {
        Ok(vec![0x9C])
    }

    pub fn popf_bytes(&self) -> Result<Vec<u8>, AsmError> {
        Ok(vec![0x9D])
    }

    pub fn retn_bytes(&self, pop: Option<u16>) -> Result<Vec<u8>, AsmError> {
        if let Some(pop_size) = pop {
            let mut output = vec![0xC2];
            output.extend_from_slice(&pop_size.to_le_bytes());
            Ok(output)
        } else {
            Ok(vec![0xC3])
        }
    }

    pub fn push_bytes(&self, operand: impl Into<Operand>) -> Result<Vec<u8>, AsmError> {
        encode_push(self.arch, operand)
    }

    pub fn pop_bytes(&self, operand: impl Into<Operand>) -> Result<Vec<u8>, AsmError> {
        encode_pop(self.arch, operand)
    }

    pub fn jmp_indirect_bytes(&self, target: impl Into<Operand>) -> Result<Vec<u8>, AsmError> {
        encode_branch_indirect(self.arch, super::encoding::branch::BranchType::Jump, target)
    }

    pub fn call_indirect_bytes(&self, target: impl Into<Operand>) -> Result<Vec<u8>, AsmError> {
        encode_branch_indirect(self.arch, super::encoding::branch::BranchType::Call, target)
    }

    pub fn jmp_rel_bytes(&self, offset: JumpOffset) -> Result<Vec<u8>, AsmError> {
        encode_branch_rel(super::encoding::branch::BranchType::Jump, offset)
    }

    pub fn call_rel_bytes(&self, offset: JumpOffset) -> Result<Vec<u8>, AsmError> {
        encode_branch_rel(super::encoding::branch::BranchType::Call, offset)
    }

    // Emits a 14byte jmp qword ptr [rip + 0] followed by the 64bit target address
    // without clobbering any registers (X86_64 only).
    pub fn jmp_abs_bytes_no_clobber(&self, target: u64) -> Result<Vec<u8>, AsmError> {
        let mut output = self.jmp_indirect_bytes(Memory::rip_rel(0, OperandSize::Bit64))?;
        output.extend_from_slice(&target.to_le_bytes());
        Ok(output)
    }

    pub fn jcc_bytes(&self, condition: Condition, offset: JumpOffset) -> Result<Vec<u8>, AsmError> {
        Ok(encode_jcc(condition, offset))
    }

    impl_jcc_methods!(
        jo_bytes => Overflow,
        jno_bytes => NotOverflow,
        jb_bytes => Below,
        jc_bytes => Below,
        jnae_bytes => Below,
        jae_bytes => AboveOrEqual,
        jnb_bytes => AboveOrEqual,
        jnc_bytes => AboveOrEqual,
        je_bytes => Equal,
        jz_bytes => Equal,
        jne_bytes => NotEqual,
        jnz_bytes => NotEqual,
        jbe_bytes => BelowOrEqual,
        jna_bytes => BelowOrEqual,
        ja_bytes => Above,
        jnbe_bytes => Above,
        js_bytes => Sign,
        jns_bytes => NotSign,
        jp_bytes => Parity,
        jpe_bytes => Parity,
        jnp_bytes => NotParity,
        jpo_bytes => NotParity,
        jl_bytes => Less,
        jnge_bytes => Less,
        jge_bytes => GreaterOrEqual,
        jnl_bytes => GreaterOrEqual,
        jle_bytes => LessOrEqual,
        jng_bytes => LessOrEqual,
        jg_bytes => Greater,
        jnle_bytes => Greater,
    );

    impl_alu_methods!(
        add_bytes => Add,
        or_bytes => Or,
        adc_bytes => Adc,
        sbb_bytes => Sbb,
        and_bytes => And,
        sub_bytes => Sub,
        xor_bytes => Xor,
        cmp_bytes => Cmp,
    );
}
