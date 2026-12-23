use super::encoding::{
    OpEncoding, RegImmMode, StackOp, encode_movups, encode_stack_op, encode_two_operands_op,
};
use super::operands::{Arch, AsmError, Operand};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Assembler {
    arch: Arch,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AluOperation {
    ADD = 0,
    OR,
    ADC,
    SBB,
    AND,
    SUB,
    XOR,
    CMP,
}

impl AluOperation {
    const fn encoding(self) -> OpEncoding {
        let op = self as u8;
        let base = op * 8;
        OpEncoding {
            rm_reg: (base, base + 1),
            reg_rm: (base + 2, base + 3),
            mem_imm: (0x80, 0x81, op),
            reg_imm: RegImmMode::ModRm { opcode_8: 0x80, opcode: 0x81, op_ext: op },
        }
    }
}

const MOV_ENCODING: OpEncoding = OpEncoding {
    rm_reg: (0x88, 0x89),
    reg_rm: (0x8A, 0x8B),
    mem_imm: (0xC6, 0xC7, 0),
    reg_imm: RegImmMode::OpcodeReg { base_8: 0xB0, base: 0xB8 },
};

const TEST_ENCODING: OpEncoding = OpEncoding {
    rm_reg: (0x84, 0x85),
    reg_rm: (0x84, 0x85),
    mem_imm: (0xF6, 0xF7, 0),
    reg_imm: RegImmMode::ModRm { opcode_8: 0xF6, opcode: 0xF7, op_ext: 0 },
};

macro_rules! impl_alu_methods {
    ($($fn_name:ident => $op:ident),+ $(,)?) => {
        $(
            pub fn $fn_name(
                &self,
                dst: impl Into<Operand>,
                src: impl Into<Operand>,
            ) -> Result<Vec<u8>, AsmError> {
                encode_two_operands_op(self.arch, AluOperation::$op.encoding(), dst, src)
            }
        )+
    };
}

impl Assembler {
    pub fn new(arch: Arch) -> Self {
        return Self { arch };
    }

    pub fn x86() -> Self {
        return Self::new(Arch::X86);
    }

    pub fn x86_64() -> Self {
        return Self::new(Arch::X86_64);
    }

    pub fn mov_bytes(
        &self,
        dst: impl Into<Operand>,
        src: impl Into<Operand>,
    ) -> Result<Vec<u8>, AsmError> {
        return encode_two_operands_op(self.arch, MOV_ENCODING, dst, src);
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
        return encode_two_operands_op(self.arch, TEST_ENCODING, dst, src);
    }

    pub fn nop_bytes(&self) -> Result<Vec<u8>, AsmError> {
        return Ok(vec![0x90]);
    }

    pub fn retn_bytes(&self, pop: Option<u16>) -> Result<Vec<u8>, AsmError> {
        if let Some(pop_size) = pop {
            let mut output = vec![0xC2];
            output.extend_from_slice(&pop_size.to_le_bytes());
            return Ok(output);
        } else {
            return Ok(vec![0xC3]);
        }
    }

    pub fn push_bytes(&self, operand: impl Into<Operand>) -> Result<Vec<u8>, AsmError> {
        encode_stack_op(self.arch, StackOp::Push, operand)
    }

    pub fn pop_bytes(&self, operand: impl Into<Operand>) -> Result<Vec<u8>, AsmError> {
        encode_stack_op(self.arch, StackOp::Pop, operand)
    }

    impl_alu_methods!(
        add_bytes => ADD,
        or_bytes => OR,
        adc_bytes => ADC,
        sbb_bytes => SBB,
        and_bytes => AND,
        sub_bytes => SUB,
        xor_bytes => XOR,
        cmp_bytes => CMP,
    );
}
