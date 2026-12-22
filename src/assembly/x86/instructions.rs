use super::encoding::{OpEncoding, RegImmMode, encode_two_operands_op};
use super::operands::{AsmError, Operand};

pub struct Assembler {}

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

macro_rules! impl_alu_methods {
    ($($fn_name:ident => $op:ident),+ $(,)?) => {
        $(
            pub fn $fn_name(
                dst: impl Into<Operand>,
                src: impl Into<Operand>,
            ) -> Result<Vec<u8>, AsmError> {
                encode_two_operands_op(AluOperation::$op.encoding(), dst, src)
            }
        )+
    };
}

impl Assembler {
    pub fn mov_bytes(
        dst: impl Into<Operand>,
        src: impl Into<Operand>,
    ) -> Result<Vec<u8>, AsmError> {
        encode_two_operands_op(MOV_ENCODING, dst, src)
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
