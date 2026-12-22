use super::*;

#[test]
fn test_mov() {
    assert_eq!(Assembler::mov_bytes(Reg64::RAX, Reg64::RBX).unwrap(), [0x48, 0x89, 0xD8]);
    assert_eq!(Assembler::mov_bytes(Reg32::EAX, Reg32::EAX).unwrap(), [0x89, 0xC0]);
    assert_eq!(Assembler::mov_bytes(Reg64::R8, Reg64::RAX).unwrap(), [0x49, 0x89, 0xC0]);
    assert_eq!(Assembler::mov_bytes(Reg64::RAX, Reg64::R15).unwrap(), [0x4C, 0x89, 0xF8]);
    assert_eq!(Assembler::mov_bytes(Reg64::R15, Reg64::R14).unwrap(), [0x4D, 0x89, 0xF7]);
}

#[test]
fn test_mov_imm() {
    assert_eq!(
        Assembler::mov_bytes(Reg64::RAX, Immediate::Unsigned(0x111)).unwrap(),
        [0x48, 0xB8, 0x11, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]
    );
    assert_eq!(
        Assembler::mov_bytes(Reg64::RAX, Immediate::Unsigned(u64::MAX)).unwrap(),
        [0x48, 0xB8, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]
    );
    assert_eq!(
        Assembler::mov_bytes(Reg64::R12, Immediate::Unsigned(0x1122334455667788)).unwrap(),
        [0x49, 0xBC, 0x88, 0x77, 0x66, 0x55, 0x44, 0x33, 0x22, 0x11]
    );
    assert_eq!(
        Assembler::mov_bytes(Reg32::EAX, Immediate::Unsigned(0x12345678)).unwrap(),
        [0xB8, 0x78, 0x56, 0x34, 0x12]
    );
    assert_eq!(
        Assembler::mov_bytes(Reg32::R15D, Immediate::Unsigned(u32::MAX as u64)).unwrap(),
        [0x41, 0xBF, 0xFF, 0xFF, 0xFF, 0xFF]
    );
    assert_eq!(
        Assembler::mov_bytes(Reg16::DI, Immediate::Unsigned(u16::MAX as u64)).unwrap(),
        [0x66, 0xBF, 0xFF, 0xFF]
    );
    assert_eq!(
        Assembler::mov_bytes(Reg8::AL, Immediate::Unsigned(u8::MAX as u64)).unwrap(),
        [0xB0, 0xFF]
    );
    assert_eq!(
        Assembler::mov_bytes(Reg8::R15B, Immediate::Unsigned(0x42)).unwrap(),
        [0x41, 0xB7, 0x42]
    );
    assert_eq!(
        Assembler::mov_bytes(Reg8::AL, Immediate::Unsigned(0x100)),
        Err(AsmError::ImmediateOutOfRange {
            size: OperandSize::Bit8,
            value: Immediate::Unsigned(0x100)
        })
    );
}

#[test]
fn test_mov_lower_regs() {
    assert_eq!(Assembler::mov_bytes(Reg32::EAX, Reg32::EBX).unwrap(), [0x89, 0xD8]);
    assert_eq!(Assembler::mov_bytes(Reg32::R8D, Reg32::EAX).unwrap(), [0x41, 0x89, 0xC0]);
    assert_eq!(Assembler::mov_bytes(Reg32::EAX, Reg32::R8D).unwrap(), [0x44, 0x89, 0xC0]);
    assert_eq!(Assembler::mov_bytes(Reg32::R9D, Reg32::R10D).unwrap(), [0x45, 0x89, 0xD1]);
    assert_eq!(Assembler::mov_bytes(Reg16::AX, Reg16::BX).unwrap(), [0x66, 0x89, 0xD8]);
    assert_eq!(
        Assembler::mov_bytes(Reg16::R8W, Immediate::Unsigned(0x1234)).unwrap(),
        [0x66, 0x41, 0xB8, 0x34, 0x12]
    );
    assert_eq!(Assembler::mov_bytes(Reg8::AL, Reg8::BL).unwrap(), [0x88, 0xD8]);
    assert_eq!(Assembler::mov_bytes(Reg8::SIL, Reg8::AL).unwrap(), [0x40, 0x88, 0xC6]);
    assert_eq!(Assembler::mov_bytes(Reg8::BPL, Reg8::DIL).unwrap(), [0x40, 0x88, 0xFD]);
    assert_eq!(
        Assembler::mov_bytes(Reg8::SPL, Immediate::Unsigned(0x12)).unwrap(),
        [0x40, 0xB4, 0x12]
    );
    assert_eq!(
        Assembler::mov_bytes(Reg8::SIL, Memory::reg(Reg64::RAX, OperandSize::Bit8)).unwrap(),
        [0x40, 0x8A, 0x30]
    );
    assert_eq!(
        Assembler::mov_bytes(Reg8::DIL, Memory::reg(Reg64::RBP, OperandSize::Bit8)).unwrap(),
        [0x40, 0x8A, 0x7D, 0x00]
    );
    assert_eq!(
        Assembler::mov_bytes(Reg8::AL, Memory::reg(Reg64::RSP, OperandSize::Bit8)).unwrap(),
        [0x8A, 0x04, 0x24]
    );
    assert_eq!(Assembler::mov_bytes(Reg8::R8B, Reg8::SIL).unwrap(), [0x41, 0x88, 0xF0]);
    assert_eq!(Assembler::mov_bytes(Reg8::SIL, Reg8::R9B).unwrap(), [0x44, 0x88, 0xCE]);
    assert_eq!(
        Assembler::mov_bytes(Reg64::RAX, Reg32::EBX),
        Err(AsmError::SizeMismatch { dst: OperandSize::Bit64, src: OperandSize::Bit32 })
    );
}

#[test]
fn test_mov_mem() {
    assert_eq!(
        Assembler::mov_bytes(Memory::reg(Reg64::RAX, OperandSize::Bit64), Reg64::RBX).unwrap(),
        [0x48, 0x89, 0x18]
    );
    assert_eq!(
        Assembler::mov_bytes(Reg64::RAX, Memory::reg(Reg64::RBX, OperandSize::Bit64)).unwrap(),
        [0x48, 0x8B, 0x03]
    );
    assert_eq!(
        Assembler::mov_bytes(Memory::reg(Reg64::RSP, OperandSize::Bit64), Reg64::RAX).unwrap(),
        [0x48, 0x89, 0x04, 0x24]
    );
    assert_eq!(
        Assembler::mov_bytes(Reg64::RAX, Memory::reg(Reg64::R12, OperandSize::Bit64)).unwrap(),
        [0x49, 0x8B, 0x04, 0x24]
    );
    assert_eq!(
        Assembler::mov_bytes(Memory::reg(Reg64::RBP, OperandSize::Bit64), Reg64::RAX).unwrap(),
        [0x48, 0x89, 0x45, 0x00]
    );
    assert_eq!(
        Assembler::mov_bytes(Reg64::RAX, Memory::reg(Reg64::R13, OperandSize::Bit64)).unwrap(),
        [0x49, 0x8B, 0x45, 0x00]
    );
    assert_eq!(
        Assembler::mov_bytes(Memory::addr(0x401000, OperandSize::Bit64), Reg64::RAX).unwrap(),
        [0x48, 0x89, 0x04, 0x25, 0x00, 0x10, 0x40, 0x00]
    );
    assert_eq!(
        Assembler::mov_bytes(Reg64::RAX, Memory::addr(0x401000, OperandSize::Bit64)).unwrap(),
        [0x48, 0x8B, 0x04, 0x25, 0x00, 0x10, 0x40, 0x00]
    );
    assert_eq!(
        Assembler::mov_bytes(Memory::addr(0x0000_0000, OperandSize::Bit32), Reg32::EAX).unwrap(),
        [0x89, 0x04, 0x25, 0x00, 0x00, 0x00, 0x00]
    );
    assert_eq!(
        Assembler::mov_bytes(Memory::addr(u32::MAX, OperandSize::Bit8), Reg8::AL).unwrap(),
        [0x88, 0x04, 0x25, 0xFF, 0xFF, 0xFF, 0xFF]
    );
    assert_eq!(
        Assembler::mov_bytes(Memory::reg(Reg64::RAX, OperandSize::Bit64), Immediate::Unsigned(0x1))
            .unwrap(),
        [0x48, 0xC7, 0x00, 0x01, 0x00, 0x00, 0x00]
    );
    assert_eq!(
        Assembler::mov_bytes(
            Memory::reg(Reg64::RAX, OperandSize::Bit64),
            Immediate::Unsigned((-1_i64) as u64)
        )
        .unwrap(),
        [0x48, 0xC7, 0x00, 0xFF, 0xFF, 0xFF, 0xFF]
    );
    assert_eq!(
        Assembler::mov_bytes(
            Memory::reg(Reg64::RAX, OperandSize::Bit16),
            Immediate::Unsigned(0xBEEF)
        )
        .unwrap(),
        [0x66, 0xC7, 0x00, 0xEF, 0xBE]
    );
    assert_eq!(
        Assembler::mov_bytes(Memory::reg(Reg64::RBP, OperandSize::Bit8), Immediate::Unsigned(0xAA))
            .unwrap(),
        [0xC6, 0x45, 0x00, 0xAA]
    );
    assert_eq!(
        Assembler::mov_bytes(Memory::addr(0x401000, OperandSize::Bit32), Immediate::Unsigned(0x1))
            .unwrap(),
        [0xC7, 0x04, 0x25, 0x00, 0x10, 0x40, 0x00, 0x01, 0x00, 0x00, 0x00]
    );
    assert_eq!(
        Assembler::mov_bytes(
            Memory::reg(Reg64::RAX, OperandSize::Bit64),
            Immediate::Unsigned(0x1_0000_0000)
        ),
        Err(AsmError::ImmediateOutOfRange {
            size: OperandSize::Bit64,
            value: Immediate::Unsigned(0x1_0000_0000)
        })
    );
    assert_eq!(
        Assembler::mov_bytes(
            Memory::reg(Reg64::RAX, OperandSize::Bit64),
            Memory::reg(Reg64::RBX, OperandSize::Bit64)
        ),
        Err(AsmError::UnsupportedOperands {
            dst: Operand::Mem(Memory::reg(Reg64::RAX, OperandSize::Bit64)),
            src: Operand::Mem(Memory::reg(Reg64::RBX, OperandSize::Bit64))
        })
    );
}

#[test]
fn test_add_reg_reg() {
    assert_eq!(Assembler::add_bytes(Reg64::RAX, Reg64::RCX).unwrap(), [0x48, 0x01, 0xC8]);
}

#[test]
fn test_add_reg_imm() {
    assert_eq!(
        Assembler::add_bytes(Reg64::RAX, Immediate::Unsigned(0x1)).unwrap(),
        [0x48, 0x81, 0xC0, 0x01, 0x00, 0x00, 0x00]
    );
    assert_eq!(
        Assembler::add_bytes(Reg64::RAX, Immediate::Unsigned(0x8000_0000)),
        Err(AsmError::ImmediateOutOfRange {
            size: OperandSize::Bit64,
            value: Immediate::Unsigned(0x8000_0000)
        })
    );
}

#[test]
fn test_add_mem() {
    assert_eq!(
        Assembler::add_bytes(Memory::reg(Reg64::RAX, OperandSize::Bit64), Reg64::RBX).unwrap(),
        [0x48, 0x01, 0x18]
    );
    assert_eq!(
        Assembler::add_bytes(Reg64::RAX, Memory::reg(Reg64::RBX, OperandSize::Bit64)).unwrap(),
        [0x48, 0x03, 0x03]
    );
    assert_eq!(
        Assembler::add_bytes(Memory::reg(Reg64::R12, OperandSize::Bit64), Reg64::R8).unwrap(),
        [0x4D, 0x01, 0x04, 0x24]
    );
    assert_eq!(
        Assembler::add_bytes(Reg32::R9D, Memory::reg(Reg64::R13, OperandSize::Bit32)).unwrap(),
        [0x45, 0x03, 0x4D, 0x00]
    );
    assert_eq!(
        Assembler::add_bytes(Memory::reg(Reg64::RAX, OperandSize::Bit8), Reg8::SIL).unwrap(),
        [0x40, 0x00, 0x30]
    );
    assert_eq!(
        Assembler::add_bytes(Memory::reg(Reg64::R13, OperandSize::Bit8), Reg8::BPL).unwrap(),
        [0x41, 0x00, 0x6D, 0x00]
    );
    assert_eq!(
        Assembler::add_bytes(Reg16::AX, Memory::addr(0x401000, OperandSize::Bit16)).unwrap(),
        [0x66, 0x03, 0x04, 0x25, 0x00, 0x10, 0x40, 0x00]
    );
    assert_eq!(
        Assembler::add_bytes(Memory::reg(Reg64::RAX, OperandSize::Bit64), Immediate::Unsigned(0x1))
            .unwrap(),
        [0x48, 0x81, 0x00, 0x01, 0x00, 0x00, 0x00]
    );
    assert_eq!(
        Assembler::add_bytes(
            Memory::addr(0x401000, OperandSize::Bit32),
            Immediate::Unsigned(0x1234)
        )
        .unwrap(),
        [0x81, 0x04, 0x25, 0x00, 0x10, 0x40, 0x00, 0x34, 0x12, 0x00, 0x00]
    );
    assert_eq!(
        Assembler::add_bytes(Memory::reg(Reg64::R8, OperandSize::Bit8), Immediate::Unsigned(0x7F))
            .unwrap(),
        [0x41, 0x80, 0x00, 0x7F]
    );
    assert_eq!(
        Assembler::add_bytes(
            Memory::reg(Reg64::RBP, OperandSize::Bit16),
            Immediate::Unsigned(0x1234)
        )
        .unwrap(),
        [0x66, 0x81, 0x45, 0x00, 0x34, 0x12]
    );
    assert_eq!(
        Assembler::add_bytes(Memory::reg(Reg64::RAX, OperandSize::Bit64), Reg32::EBX),
        Err(AsmError::SizeMismatch { dst: OperandSize::Bit64, src: OperandSize::Bit32 })
    );
    assert_eq!(
        Assembler::add_bytes(Reg32::EAX, Memory::reg(Reg64::RBX, OperandSize::Bit64)),
        Err(AsmError::SizeMismatch { dst: OperandSize::Bit32, src: OperandSize::Bit64 })
    );
    assert_eq!(
        Assembler::add_bytes(
            Memory::reg(Reg64::RAX, OperandSize::Bit64),
            Immediate::Unsigned(0x8000_0000)
        ),
        Err(AsmError::ImmediateOutOfRange {
            size: OperandSize::Bit64,
            value: Immediate::Unsigned(0x8000_0000)
        })
    );
    assert_eq!(
        Assembler::add_bytes(
            Memory::reg(Reg64::RAX, OperandSize::Bit64),
            Memory::reg(Reg64::RBX, OperandSize::Bit64)
        ),
        Err(AsmError::UnsupportedOperands {
            dst: Operand::Mem(Memory::reg(Reg64::RAX, OperandSize::Bit64)),
            src: Operand::Mem(Memory::reg(Reg64::RBX, OperandSize::Bit64)),
        })
    );
}

#[test]
fn test_all_alu_reg_reg() {
    // 64-bit RAX, RBX across every remaining ALU op
    assert_eq!(Assembler::or_bytes(Reg64::RAX, Reg64::RBX).unwrap(), [0x48, 0x09, 0xD8]);
    assert_eq!(Assembler::adc_bytes(Reg64::RAX, Reg64::RBX).unwrap(), [0x48, 0x11, 0xD8]);
    assert_eq!(Assembler::sbb_bytes(Reg64::RAX, Reg64::RBX).unwrap(), [0x48, 0x19, 0xD8]);
    assert_eq!(Assembler::and_bytes(Reg64::RAX, Reg64::RBX).unwrap(), [0x48, 0x21, 0xD8]);
    assert_eq!(Assembler::sub_bytes(Reg64::RAX, Reg64::RBX).unwrap(), [0x48, 0x29, 0xD8]);
    assert_eq!(Assembler::xor_bytes(Reg64::RAX, Reg64::RBX).unwrap(), [0x48, 0x31, 0xD8]);
    assert_eq!(Assembler::cmp_bytes(Reg64::RAX, Reg64::RBX).unwrap(), [0x48, 0x39, 0xD8]);

    // Self-register idioms & lower widths
    assert_eq!(Assembler::xor_bytes(Reg64::RAX, Reg64::RAX).unwrap(), [0x48, 0x31, 0xC0]);
    assert_eq!(Assembler::xor_bytes(Reg32::R8D, Reg32::R8D).unwrap(), [0x45, 0x31, 0xC0]);
    assert_eq!(Assembler::sub_bytes(Reg16::CX, Reg16::DX).unwrap(), [0x66, 0x29, 0xD1]);
    assert_eq!(Assembler::or_bytes(Reg8::AL, Reg8::BL).unwrap(), [0x08, 0xD8]);

    // 8-bit SPL/BPL/SIL/DIL REX edge cases + R8B..R15B
    assert_eq!(Assembler::sub_bytes(Reg8::SPL, Reg8::BPL).unwrap(), [0x40, 0x28, 0xEC]);
    assert_eq!(Assembler::xor_bytes(Reg8::DIL, Reg8::DIL).unwrap(), [0x40, 0x30, 0xFF]);
    assert_eq!(Assembler::cmp_bytes(Reg8::R15B, Reg8::SIL).unwrap(), [0x41, 0x38, 0xF7]);
    assert_eq!(Assembler::and_bytes(Reg8::BPL, Reg8::R12B).unwrap(), [0x44, 0x20, 0xE5]);

    // 64-bit REX.R / REX.B / REX.RB combinations
    assert_eq!(Assembler::adc_bytes(Reg64::R15, Reg64::RBX).unwrap(), [0x49, 0x11, 0xDF]);
    assert_eq!(Assembler::sbb_bytes(Reg64::RAX, Reg64::R15).unwrap(), [0x4C, 0x19, 0xF8]);
    assert_eq!(Assembler::cmp_bytes(Reg64::R14, Reg64::R15).unwrap(), [0x4D, 0x39, 0xFE]);
}

#[test]
fn test_all_alu_reg_imm() {
    assert_eq!(
        Assembler::or_bytes(Reg64::RAX, Immediate::Unsigned(0x12345678)).unwrap(),
        [0x48, 0x81, 0xC8, 0x78, 0x56, 0x34, 0x12]
    );
    assert_eq!(
        Assembler::adc_bytes(Reg64::RAX, Immediate::Unsigned(0x12345678)).unwrap(),
        [0x48, 0x81, 0xD0, 0x78, 0x56, 0x34, 0x12]
    );
    assert_eq!(
        Assembler::sbb_bytes(Reg64::RAX, Immediate::Unsigned(0x12345678)).unwrap(),
        [0x48, 0x81, 0xD8, 0x78, 0x56, 0x34, 0x12]
    );
    assert_eq!(
        Assembler::and_bytes(Reg64::RAX, Immediate::Unsigned(0x12345678)).unwrap(),
        [0x48, 0x81, 0xE0, 0x78, 0x56, 0x34, 0x12]
    );
    assert_eq!(
        Assembler::sub_bytes(Reg64::RAX, Immediate::Unsigned(0x12345678)).unwrap(),
        [0x48, 0x81, 0xE8, 0x78, 0x56, 0x34, 0x12]
    );
    assert_eq!(
        Assembler::xor_bytes(Reg64::RAX, Immediate::Unsigned(0x12345678)).unwrap(),
        [0x48, 0x81, 0xF0, 0x78, 0x56, 0x34, 0x12]
    );
    assert_eq!(
        Assembler::cmp_bytes(Reg64::RAX, Immediate::Unsigned(0x12345678)).unwrap(),
        [0x48, 0x81, 0xF8, 0x78, 0x56, 0x34, 0x12]
    );

    // Lower widths + SPL/BPL/SIL/DIL + R8..R15
    assert_eq!(
        Assembler::sub_bytes(Reg32::R11D, Immediate::Unsigned(0x10)).unwrap(),
        [0x41, 0x81, 0xEB, 0x10, 0x00, 0x00, 0x00]
    );
    assert_eq!(
        Assembler::cmp_bytes(Reg16::R8W, Immediate::Unsigned(0xABCD)).unwrap(),
        [0x66, 0x41, 0x81, 0xF8, 0xCD, 0xAB]
    );
    assert_eq!(
        Assembler::xor_bytes(Reg8::DIL, Immediate::Unsigned(0x55)).unwrap(),
        [0x40, 0x80, 0xF7, 0x55]
    );
    assert_eq!(
        Assembler::and_bytes(Reg8::AL, Immediate::Unsigned(0x0F)).unwrap(),
        [0x80, 0xE0, 0x0F]
    );

    // 64-bit signed i32 boundaries (i32::MAX, -1, i32::MIN, and 1 past each bound)
    assert_eq!(
        Assembler::add_bytes(Reg64::RAX, Immediate::Unsigned(i32::MAX as u64)).unwrap(),
        [0x48, 0x81, 0xC0, 0xFF, 0xFF, 0xFF, 0x7F]
    );
    assert_eq!(
        Assembler::sub_bytes(Reg64::RAX, Immediate::Unsigned((-1_i64) as u64)).unwrap(),
        [0x48, 0x81, 0xE8, 0xFF, 0xFF, 0xFF, 0xFF]
    );
    assert_eq!(
        Assembler::cmp_bytes(Reg64::RAX, Immediate::Unsigned((i32::MIN as i64) as u64)).unwrap(),
        [0x48, 0x81, 0xF8, 0x00, 0x00, 0x00, 0x80]
    );
    assert_eq!(
        Assembler::cmp_bytes(Reg64::RAX, Immediate::Unsigned(((i32::MIN as i64) - 1) as u64)),
        Err(AsmError::ImmediateOutOfRange {
            size: OperandSize::Bit64,
            value: Immediate::Unsigned(((i32::MIN as i64) - 1) as u64),
        })
    );
}

#[test]
fn test_all_alu_mem() {
    // mem <- reg and reg <- mem across OR, ADC, SBB, AND, SUB, XOR, CMP
    assert_eq!(
        Assembler::or_bytes(Reg16::R10W, Memory::reg(Reg64::RAX, OperandSize::Bit16)).unwrap(),
        [0x66, 0x44, 0x0B, 0x10]
    );
    assert_eq!(
        Assembler::adc_bytes(Reg64::R8, Memory::reg(Reg64::R13, OperandSize::Bit64)).unwrap(),
        [0x4D, 0x13, 0x45, 0x00]
    );
    assert_eq!(
        Assembler::sbb_bytes(Memory::reg(Reg64::RSP, OperandSize::Bit32), Reg32::EBX).unwrap(),
        [0x19, 0x1C, 0x24]
    );
    assert_eq!(
        Assembler::and_bytes(Memory::addr(0x402000, OperandSize::Bit64), Reg64::RCX).unwrap(),
        [0x48, 0x21, 0x0C, 0x25, 0x00, 0x20, 0x40, 0x00]
    );
    assert_eq!(
        Assembler::sub_bytes(Reg64::R14, Memory::reg(Reg64::R12, OperandSize::Bit64)).unwrap(),
        [0x4D, 0x2B, 0x34, 0x24]
    );
    assert_eq!(
        Assembler::xor_bytes(Memory::reg(Reg64::RBP, OperandSize::Bit32), Reg32::R15D).unwrap(),
        [0x44, 0x31, 0x7D, 0x00]
    );
    assert_eq!(
        Assembler::cmp_bytes(Reg8::R11B, Memory::reg(Reg64::R12, OperandSize::Bit8)).unwrap(),
        [0x45, 0x3A, 0x1C, 0x24]
    );
    assert_eq!(
        Assembler::cmp_bytes(Memory::reg(Reg64::RSP, OperandSize::Bit8), Reg8::SPL).unwrap(),
        [0x40, 0x38, 0x24, 0x24]
    );

    // 8-bit mem <- imm with /4..=/7 MUST NOT emit a 0x40 REX byte
    assert_eq!(
        Assembler::and_bytes(Memory::reg(Reg64::RAX, OperandSize::Bit8), Immediate::Unsigned(0x0F))
            .unwrap(),
        [0x80, 0x20, 0x0F]
    );
    assert_eq!(
        Assembler::sub_bytes(Memory::reg(Reg64::RAX, OperandSize::Bit8), Immediate::Unsigned(0x01))
            .unwrap(),
        [0x80, 0x28, 0x01]
    );
    assert_eq!(
        Assembler::xor_bytes(Memory::reg(Reg64::RAX, OperandSize::Bit8), Immediate::Unsigned(0x01))
            .unwrap(),
        [0x80, 0x30, 0x01]
    );
    assert_eq!(
        Assembler::cmp_bytes(Memory::reg(Reg64::RAX, OperandSize::Bit8), Immediate::Unsigned(0x01))
            .unwrap(),
        [0x80, 0x38, 0x01]
    );

    // 64-bit / 32-bit / 16-bit mem <- imm
    assert_eq!(
        Assembler::sub_bytes(
            Memory::reg(Reg64::R11, OperandSize::Bit64),
            Immediate::Unsigned((i32::MIN as i64) as u64)
        )
        .unwrap(),
        [0x49, 0x81, 0x2B, 0x00, 0x00, 0x00, 0x80]
    );
    assert_eq!(
        Assembler::xor_bytes(
            Memory::reg(Reg64::R12, OperandSize::Bit32),
            Immediate::Unsigned(0xDEAD_BEEF)
        )
        .unwrap(),
        [0x41, 0x81, 0x34, 0x24, 0xEF, 0xBE, 0xAD, 0xDE]
    );
    assert_eq!(
        Assembler::cmp_bytes(
            Memory::addr(0x401000, OperandSize::Bit16),
            Immediate::Unsigned(0x1234)
        )
        .unwrap(),
        [0x66, 0x81, 0x3C, 0x25, 0x00, 0x10, 0x40, 0x00, 0x34, 0x12]
    );
}

#[test]
fn test_error_cases() {
    // Size mismatches
    assert_eq!(
        Assembler::sub_bytes(Reg16::AX, Reg8::AL),
        Err(AsmError::SizeMismatch { dst: OperandSize::Bit16, src: OperandSize::Bit8 })
    );
    assert_eq!(
        Assembler::xor_bytes(Memory::reg(Reg64::RAX, OperandSize::Bit8), Reg16::AX),
        Err(AsmError::SizeMismatch { dst: OperandSize::Bit8, src: OperandSize::Bit16 })
    );
    assert_eq!(
        Assembler::cmp_bytes(Reg64::RAX, Memory::reg(Reg64::RBX, OperandSize::Bit32)),
        Err(AsmError::SizeMismatch { dst: OperandSize::Bit64, src: OperandSize::Bit32 })
    );

    // Immediate bounds for Bit8, Bit16, Bit32, Bit64
    assert_eq!(
        Assembler::or_bytes(Reg8::AL, Immediate::Unsigned(0x100)),
        Err(AsmError::ImmediateOutOfRange {
            size: OperandSize::Bit8,
            value: Immediate::Unsigned(0x100)
        })
    );
    assert_eq!(
        Assembler::and_bytes(Reg16::AX, Immediate::Unsigned(0x1_0000)),
        Err(AsmError::ImmediateOutOfRange {
            size: OperandSize::Bit16,
            value: Immediate::Unsigned(0x1_0000)
        })
    );
    assert_eq!(
        Assembler::adc_bytes(Reg32::EAX, Immediate::Unsigned(0x1_0000_0000)),
        Err(AsmError::ImmediateOutOfRange {
            size: OperandSize::Bit32,
            value: Immediate::Unsigned(0x1_0000_0000)
        })
    );
    assert_eq!(
        Assembler::sbb_bytes(
            Memory::reg(Reg64::RAX, OperandSize::Bit16),
            Immediate::Unsigned(0x1_0000)
        ),
        Err(AsmError::ImmediateOutOfRange {
            size: OperandSize::Bit16,
            value: Immediate::Unsigned(0x1_0000)
        })
    );

    // Invalid operand combinations (Imm as dst, Mem->Mem)
    assert_eq!(
        Assembler::mov_bytes(Immediate::Unsigned(0x1), Reg64::RAX),
        Err(AsmError::UnsupportedOperands {
            dst: Operand::Imm(Immediate::Unsigned(0x1)),
            src: Operand::from(Reg64::RAX),
        })
    );
    assert_eq!(
        Assembler::add_bytes(Immediate::Unsigned(0x1), Memory::reg(Reg64::RAX, OperandSize::Bit64)),
        Err(AsmError::UnsupportedOperands {
            dst: Operand::Imm(Immediate::Unsigned(0x1)),
            src: Operand::Mem(Memory::reg(Reg64::RAX, OperandSize::Bit64)),
        })
    );
    assert_eq!(
        Assembler::sub_bytes(Immediate::Unsigned(0x1), Immediate::Unsigned(0x2)),
        Err(AsmError::UnsupportedOperands {
            dst: Operand::Imm(Immediate::Unsigned(0x1)),
            src: Operand::Imm(Immediate::Unsigned(0x2)),
        })
    );
    assert_eq!(
        Assembler::cmp_bytes(
            Memory::reg(Reg64::RAX, OperandSize::Bit64),
            Memory::reg(Reg64::RBX, OperandSize::Bit64)
        ),
        Err(AsmError::UnsupportedOperands {
            dst: Operand::Mem(Memory::reg(Reg64::RAX, OperandSize::Bit64)),
            src: Operand::Mem(Memory::reg(Reg64::RBX, OperandSize::Bit64)),
        })
    );
}

#[test]
fn test_signed_immediates() {
    assert_eq!(
        Assembler::add_bytes(Reg64::RAX, Immediate::Signed(-1)).unwrap(),
        [0x48, 0x81, 0xC0, 0xFF, 0xFF, 0xFF, 0xFF]
    );
    assert_eq!(
        Assembler::add_bytes(Reg32::EAX, Immediate::Signed(-1)).unwrap(),
        [0x81, 0xC0, 0xFF, 0xFF, 0xFF, 0xFF]
    );
    assert_eq!(
        Assembler::sub_bytes(Reg16::AX, Immediate::Signed(-2)).unwrap(),
        [0x66, 0x81, 0xE8, 0xFE, 0xFF]
    );
    assert_eq!(Assembler::mov_bytes(Reg8::AL, Immediate::Signed(-1)).unwrap(), [0xB0, 0xFF]);
    assert_eq!(
        Assembler::mov_bytes(Reg8::SIL, Immediate::Signed(-128)).unwrap(),
        [0x40, 0xB6, 0x80]
    );
    assert_eq!(
        Assembler::mov_bytes(Reg64::RAX, Immediate::Signed(i64::MIN)).unwrap(),
        [0x48, 0xB8, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x80]
    );
    assert_eq!(
        Assembler::add_bytes(Memory::reg(Reg64::RAX, OperandSize::Bit8), Immediate::Signed(-5))
            .unwrap(),
        [0x80, 0x00, 0xFB]
    );

    assert_eq!(
        Assembler::add_bytes(Reg8::AL, Immediate::Signed(-129)),
        Err(AsmError::ImmediateOutOfRange {
            size: OperandSize::Bit8,
            value: Immediate::Signed(-129),
        })
    );
    assert_eq!(
        Assembler::mov_bytes(Reg16::AX, Immediate::Signed(i16::MIN as i64 - 1)),
        Err(AsmError::ImmediateOutOfRange {
            size: OperandSize::Bit16,
            value: Immediate::Signed(i16::MIN as i64 - 1),
        })
    );
    assert_eq!(
        Assembler::sub_bytes(Reg32::EAX, Immediate::Signed(i32::MIN as i64 - 1)),
        Err(AsmError::ImmediateOutOfRange {
            size: OperandSize::Bit32,
            value: Immediate::Signed(i32::MIN as i64 - 1),
        })
    );
    assert_eq!(
        Assembler::add_bytes(Reg64::RAX, Immediate::Signed(i32::MIN as i64 - 1)),
        Err(AsmError::ImmediateOutOfRange {
            size: OperandSize::Bit64,
            value: Immediate::Signed(i32::MIN as i64 - 1),
        })
    );
}
