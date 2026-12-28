use super::*;

#[test]
fn test_mov() {
    let asm = Assembler::x86_64();
    assert_eq!(asm.mov_bytes(Reg64::RAX, Reg64::RBX).unwrap(), [0x48, 0x89, 0xD8]);
    assert_eq!(asm.mov_bytes(Reg32::EAX, Reg32::EAX).unwrap(), [0x89, 0xC0]);
    assert_eq!(asm.mov_bytes(Reg64::R8, Reg64::RAX).unwrap(), [0x49, 0x89, 0xC0]);
    assert_eq!(asm.mov_bytes(Reg64::RAX, Reg64::R15).unwrap(), [0x4C, 0x89, 0xF8]);
    assert_eq!(asm.mov_bytes(Reg64::R15, Reg64::R14).unwrap(), [0x4D, 0x89, 0xF7]);
}

#[test]
fn test_mov_imm() {
    let asm = Assembler::x86_64();
    assert_eq!(
        asm.mov_bytes(Reg64::RAX, Immediate::Unsigned(0x111)).unwrap(),
        [0x48, 0xB8, 0x11, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]
    );
    assert_eq!(
        asm.mov_bytes(Reg64::RAX, Immediate::Unsigned(u64::MAX)).unwrap(),
        [0x48, 0xB8, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]
    );
    assert_eq!(
        asm.mov_bytes(Reg64::R12, Immediate::Unsigned(0x1122334455667788)).unwrap(),
        [0x49, 0xBC, 0x88, 0x77, 0x66, 0x55, 0x44, 0x33, 0x22, 0x11]
    );
    assert_eq!(
        asm.mov_bytes(Reg32::EAX, Immediate::Unsigned(0x12345678)).unwrap(),
        [0xB8, 0x78, 0x56, 0x34, 0x12]
    );
    assert_eq!(
        asm.mov_bytes(Reg32::R15D, Immediate::Unsigned(u32::MAX as u64)).unwrap(),
        [0x41, 0xBF, 0xFF, 0xFF, 0xFF, 0xFF]
    );
    assert_eq!(
        asm.mov_bytes(Reg16::DI, Immediate::Unsigned(u16::MAX as u64)).unwrap(),
        [0x66, 0xBF, 0xFF, 0xFF]
    );
    assert_eq!(asm.mov_bytes(Reg8::AL, Immediate::Unsigned(u8::MAX as u64)).unwrap(), [0xB0, 0xFF]);
    assert_eq!(asm.mov_bytes(Reg8::R15B, Immediate::Unsigned(0x42)).unwrap(), [0x41, 0xB7, 0x42]);
    assert_eq!(
        asm.mov_bytes(Reg8::AL, Immediate::Unsigned(0x100)),
        Err(AsmError::ImmediateOutOfRange {
            size: OperandSize::Bit8,
            value: Immediate::Unsigned(0x100)
        })
    );
}

#[test]
fn test_mov_lower_regs() {
    let asm = Assembler::x86_64();
    assert_eq!(asm.mov_bytes(Reg32::EAX, Reg32::EBX).unwrap(), [0x89, 0xD8]);
    assert_eq!(asm.mov_bytes(Reg32::R8D, Reg32::EAX).unwrap(), [0x41, 0x89, 0xC0]);
    assert_eq!(asm.mov_bytes(Reg32::EAX, Reg32::R8D).unwrap(), [0x44, 0x89, 0xC0]);
    assert_eq!(asm.mov_bytes(Reg32::R9D, Reg32::R10D).unwrap(), [0x45, 0x89, 0xD1]);
    assert_eq!(asm.mov_bytes(Reg16::AX, Reg16::BX).unwrap(), [0x66, 0x89, 0xD8]);
    assert_eq!(
        asm.mov_bytes(Reg16::R8W, Immediate::Unsigned(0x1234)).unwrap(),
        [0x66, 0x41, 0xB8, 0x34, 0x12]
    );
    assert_eq!(asm.mov_bytes(Reg8::AL, Reg8::BL).unwrap(), [0x88, 0xD8]);
    assert_eq!(asm.mov_bytes(Reg8::SIL, Reg8::AL).unwrap(), [0x40, 0x88, 0xC6]);
    assert_eq!(asm.mov_bytes(Reg8::BPL, Reg8::DIL).unwrap(), [0x40, 0x88, 0xFD]);
    assert_eq!(asm.mov_bytes(Reg8::SPL, Immediate::Unsigned(0x12)).unwrap(), [0x40, 0xB4, 0x12]);
    assert_eq!(
        asm.mov_bytes(Reg8::SIL, Memory::reg(Reg64::RAX, OperandSize::Bit8)).unwrap(),
        [0x40, 0x8A, 0x30]
    );
    assert_eq!(
        asm.mov_bytes(Reg8::DIL, Memory::reg(Reg64::RBP, OperandSize::Bit8)).unwrap(),
        [0x40, 0x8A, 0x7D, 0x00]
    );
    assert_eq!(
        asm.mov_bytes(Reg8::AL, Memory::reg(Reg64::RSP, OperandSize::Bit8)).unwrap(),
        [0x8A, 0x04, 0x24]
    );
    assert_eq!(asm.mov_bytes(Reg8::R8B, Reg8::SIL).unwrap(), [0x41, 0x88, 0xF0]);
    assert_eq!(asm.mov_bytes(Reg8::SIL, Reg8::R9B).unwrap(), [0x44, 0x88, 0xCE]);
    assert_eq!(
        asm.mov_bytes(Reg64::RAX, Reg32::EBX),
        Err(AsmError::SizeMismatch { dst: OperandSize::Bit64, src: OperandSize::Bit32 })
    );
}

#[test]
fn test_mov_mem() {
    let asm = Assembler::x86_64();
    assert_eq!(
        asm.mov_bytes(Memory::reg(Reg64::RAX, OperandSize::Bit64), Reg64::RBX).unwrap(),
        [0x48, 0x89, 0x18]
    );
    assert_eq!(
        asm.mov_bytes(Reg64::RAX, Memory::reg(Reg64::RBX, OperandSize::Bit64)).unwrap(),
        [0x48, 0x8B, 0x03]
    );
    assert_eq!(
        asm.mov_bytes(Memory::reg(Reg64::RSP, OperandSize::Bit64), Reg64::RAX).unwrap(),
        [0x48, 0x89, 0x04, 0x24]
    );
    assert_eq!(
        asm.mov_bytes(Reg64::RAX, Memory::reg(Reg64::R12, OperandSize::Bit64)).unwrap(),
        [0x49, 0x8B, 0x04, 0x24]
    );
    assert_eq!(
        asm.mov_bytes(Memory::reg(Reg64::RBP, OperandSize::Bit64), Reg64::RAX).unwrap(),
        [0x48, 0x89, 0x45, 0x00]
    );
    assert_eq!(
        asm.mov_bytes(Reg64::RAX, Memory::reg(Reg64::R13, OperandSize::Bit64)).unwrap(),
        [0x49, 0x8B, 0x45, 0x00]
    );
    assert_eq!(
        asm.mov_bytes(Memory::addr(0x401000, OperandSize::Bit64), Reg64::RAX).unwrap(),
        [0x48, 0x89, 0x04, 0x25, 0x00, 0x10, 0x40, 0x00]
    );
    assert_eq!(
        asm.mov_bytes(Reg64::RAX, Memory::addr(0x401000, OperandSize::Bit64)).unwrap(),
        [0x48, 0x8B, 0x04, 0x25, 0x00, 0x10, 0x40, 0x00]
    );
    assert_eq!(
        asm.mov_bytes(Memory::addr(0x0000_0000, OperandSize::Bit32), Reg32::EAX).unwrap(),
        [0x89, 0x04, 0x25, 0x00, 0x00, 0x00, 0x00]
    );
    assert_eq!(
        asm.mov_bytes(Memory::addr(u32::MAX, OperandSize::Bit8), Reg8::AL).unwrap(),
        [0x88, 0x04, 0x25, 0xFF, 0xFF, 0xFF, 0xFF]
    );
    assert_eq!(
        asm.mov_bytes(Memory::reg(Reg64::RAX, OperandSize::Bit64), Immediate::Unsigned(0x1))
            .unwrap(),
        [0x48, 0xC7, 0x00, 0x01, 0x00, 0x00, 0x00]
    );
    assert_eq!(
        asm.mov_bytes(
            Memory::reg(Reg64::RAX, OperandSize::Bit64),
            Immediate::Unsigned((-1_i64) as u64)
        )
        .unwrap(),
        [0x48, 0xC7, 0x00, 0xFF, 0xFF, 0xFF, 0xFF]
    );
    assert_eq!(
        asm.mov_bytes(Memory::reg(Reg64::RAX, OperandSize::Bit16), Immediate::Unsigned(0xBEEF))
            .unwrap(),
        [0x66, 0xC7, 0x00, 0xEF, 0xBE]
    );
    assert_eq!(
        asm.mov_bytes(Memory::reg(Reg64::RBP, OperandSize::Bit8), Immediate::Unsigned(0xAA))
            .unwrap(),
        [0xC6, 0x45, 0x00, 0xAA]
    );
    assert_eq!(
        asm.mov_bytes(Memory::addr(0x401000, OperandSize::Bit32), Immediate::Unsigned(0x1))
            .unwrap(),
        [0xC7, 0x04, 0x25, 0x00, 0x10, 0x40, 0x00, 0x01, 0x00, 0x00, 0x00]
    );
    assert_eq!(
        asm.mov_bytes(
            Memory::reg(Reg64::RAX, OperandSize::Bit64),
            Immediate::Unsigned(0x1_0000_0000)
        ),
        Err(AsmError::ImmediateOutOfRange {
            size: OperandSize::Bit64,
            value: Immediate::Unsigned(0x1_0000_0000)
        })
    );
    assert_eq!(
        asm.mov_bytes(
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
    let asm = Assembler::x86_64();
    assert_eq!(asm.add_bytes(Reg64::RAX, Reg64::RCX).unwrap(), [0x48, 0x01, 0xC8]);
}

#[test]
fn test_add_reg_imm() {
    let asm = Assembler::x86_64();
    assert_eq!(
        asm.add_bytes(Reg64::RAX, Immediate::Unsigned(0x1)).unwrap(),
        [0x48, 0x81, 0xC0, 0x01, 0x00, 0x00, 0x00]
    );
    assert_eq!(
        asm.add_bytes(Reg64::RAX, Immediate::Unsigned(0x8000_0000)),
        Err(AsmError::ImmediateOutOfRange {
            size: OperandSize::Bit64,
            value: Immediate::Unsigned(0x8000_0000)
        })
    );
}

#[test]
fn test_add_mem() {
    let asm = Assembler::x86_64();
    assert_eq!(
        asm.add_bytes(Memory::reg(Reg64::RAX, OperandSize::Bit64), Reg64::RBX).unwrap(),
        [0x48, 0x01, 0x18]
    );
    assert_eq!(
        asm.add_bytes(Reg64::RAX, Memory::reg(Reg64::RBX, OperandSize::Bit64)).unwrap(),
        [0x48, 0x03, 0x03]
    );
    assert_eq!(
        asm.add_bytes(Memory::reg(Reg64::R12, OperandSize::Bit64), Reg64::R8).unwrap(),
        [0x4D, 0x01, 0x04, 0x24]
    );
    assert_eq!(
        asm.add_bytes(Reg32::R9D, Memory::reg(Reg64::R13, OperandSize::Bit32)).unwrap(),
        [0x45, 0x03, 0x4D, 0x00]
    );
    assert_eq!(
        asm.add_bytes(Memory::reg(Reg64::RAX, OperandSize::Bit8), Reg8::SIL).unwrap(),
        [0x40, 0x00, 0x30]
    );
    assert_eq!(
        asm.add_bytes(Memory::reg(Reg64::R13, OperandSize::Bit8), Reg8::BPL).unwrap(),
        [0x41, 0x00, 0x6D, 0x00]
    );
    assert_eq!(
        asm.add_bytes(Reg16::AX, Memory::addr(0x401000, OperandSize::Bit16)).unwrap(),
        [0x66, 0x03, 0x04, 0x25, 0x00, 0x10, 0x40, 0x00]
    );
    assert_eq!(
        asm.add_bytes(Memory::reg(Reg64::RAX, OperandSize::Bit64), Immediate::Unsigned(0x1))
            .unwrap(),
        [0x48, 0x81, 0x00, 0x01, 0x00, 0x00, 0x00]
    );
    assert_eq!(
        asm.add_bytes(Memory::addr(0x401000, OperandSize::Bit32), Immediate::Unsigned(0x1234))
            .unwrap(),
        [0x81, 0x04, 0x25, 0x00, 0x10, 0x40, 0x00, 0x34, 0x12, 0x00, 0x00]
    );
    assert_eq!(
        asm.add_bytes(Memory::reg(Reg64::R8, OperandSize::Bit8), Immediate::Unsigned(0x7F))
            .unwrap(),
        [0x41, 0x80, 0x00, 0x7F]
    );
    assert_eq!(
        asm.add_bytes(Memory::reg(Reg64::RBP, OperandSize::Bit16), Immediate::Unsigned(0x1234))
            .unwrap(),
        [0x66, 0x81, 0x45, 0x00, 0x34, 0x12]
    );
    assert_eq!(
        asm.add_bytes(Memory::reg(Reg64::RAX, OperandSize::Bit64), Reg32::EBX),
        Err(AsmError::SizeMismatch { dst: OperandSize::Bit64, src: OperandSize::Bit32 })
    );
    assert_eq!(
        asm.add_bytes(Reg32::EAX, Memory::reg(Reg64::RBX, OperandSize::Bit64)),
        Err(AsmError::SizeMismatch { dst: OperandSize::Bit32, src: OperandSize::Bit64 })
    );
    assert_eq!(
        asm.add_bytes(
            Memory::reg(Reg64::RAX, OperandSize::Bit64),
            Immediate::Unsigned(0x8000_0000)
        ),
        Err(AsmError::ImmediateOutOfRange {
            size: OperandSize::Bit64,
            value: Immediate::Unsigned(0x8000_0000)
        })
    );
    assert_eq!(
        asm.add_bytes(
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
    let asm = Assembler::x86_64();
    // 64-bit RAX, RBX across every remaining ALU op
    assert_eq!(asm.or_bytes(Reg64::RAX, Reg64::RBX).unwrap(), [0x48, 0x09, 0xD8]);
    assert_eq!(asm.adc_bytes(Reg64::RAX, Reg64::RBX).unwrap(), [0x48, 0x11, 0xD8]);
    assert_eq!(asm.sbb_bytes(Reg64::RAX, Reg64::RBX).unwrap(), [0x48, 0x19, 0xD8]);
    assert_eq!(asm.and_bytes(Reg64::RAX, Reg64::RBX).unwrap(), [0x48, 0x21, 0xD8]);
    assert_eq!(asm.sub_bytes(Reg64::RAX, Reg64::RBX).unwrap(), [0x48, 0x29, 0xD8]);
    assert_eq!(asm.xor_bytes(Reg64::RAX, Reg64::RBX).unwrap(), [0x48, 0x31, 0xD8]);
    assert_eq!(asm.cmp_bytes(Reg64::RAX, Reg64::RBX).unwrap(), [0x48, 0x39, 0xD8]);

    // Self-register idioms & lower widths
    assert_eq!(asm.xor_bytes(Reg64::RAX, Reg64::RAX).unwrap(), [0x48, 0x31, 0xC0]);
    assert_eq!(asm.xor_bytes(Reg32::R8D, Reg32::R8D).unwrap(), [0x45, 0x31, 0xC0]);
    assert_eq!(asm.sub_bytes(Reg16::CX, Reg16::DX).unwrap(), [0x66, 0x29, 0xD1]);
    assert_eq!(asm.or_bytes(Reg8::AL, Reg8::BL).unwrap(), [0x08, 0xD8]);

    // 8-bit SPL/BPL/SIL/DIL REX edge cases + R8B..R15B
    assert_eq!(asm.sub_bytes(Reg8::SPL, Reg8::BPL).unwrap(), [0x40, 0x28, 0xEC]);
    assert_eq!(asm.xor_bytes(Reg8::DIL, Reg8::DIL).unwrap(), [0x40, 0x30, 0xFF]);
    assert_eq!(asm.cmp_bytes(Reg8::R15B, Reg8::SIL).unwrap(), [0x41, 0x38, 0xF7]);
    assert_eq!(asm.and_bytes(Reg8::BPL, Reg8::R12B).unwrap(), [0x44, 0x20, 0xE5]);

    // 64-bit REX.R / REX.B / REX.RB combinations
    assert_eq!(asm.adc_bytes(Reg64::R15, Reg64::RBX).unwrap(), [0x49, 0x11, 0xDF]);
    assert_eq!(asm.sbb_bytes(Reg64::RAX, Reg64::R15).unwrap(), [0x4C, 0x19, 0xF8]);
    assert_eq!(asm.cmp_bytes(Reg64::R14, Reg64::R15).unwrap(), [0x4D, 0x39, 0xFE]);
}

#[test]
fn test_all_alu_reg_imm() {
    let asm = Assembler::x86_64();
    assert_eq!(
        asm.or_bytes(Reg64::RAX, Immediate::Unsigned(0x12345678)).unwrap(),
        [0x48, 0x81, 0xC8, 0x78, 0x56, 0x34, 0x12]
    );
    assert_eq!(
        asm.adc_bytes(Reg64::RAX, Immediate::Unsigned(0x12345678)).unwrap(),
        [0x48, 0x81, 0xD0, 0x78, 0x56, 0x34, 0x12]
    );
    assert_eq!(
        asm.sbb_bytes(Reg64::RAX, Immediate::Unsigned(0x12345678)).unwrap(),
        [0x48, 0x81, 0xD8, 0x78, 0x56, 0x34, 0x12]
    );
    assert_eq!(
        asm.and_bytes(Reg64::RAX, Immediate::Unsigned(0x12345678)).unwrap(),
        [0x48, 0x81, 0xE0, 0x78, 0x56, 0x34, 0x12]
    );
    assert_eq!(
        asm.sub_bytes(Reg64::RAX, Immediate::Unsigned(0x12345678)).unwrap(),
        [0x48, 0x81, 0xE8, 0x78, 0x56, 0x34, 0x12]
    );
    assert_eq!(
        asm.xor_bytes(Reg64::RAX, Immediate::Unsigned(0x12345678)).unwrap(),
        [0x48, 0x81, 0xF0, 0x78, 0x56, 0x34, 0x12]
    );
    assert_eq!(
        asm.cmp_bytes(Reg64::RAX, Immediate::Unsigned(0x12345678)).unwrap(),
        [0x48, 0x81, 0xF8, 0x78, 0x56, 0x34, 0x12]
    );

    // Lower widths + SPL/BPL/SIL/DIL + R8..R15
    assert_eq!(
        asm.sub_bytes(Reg32::R11D, Immediate::Unsigned(0x10)).unwrap(),
        [0x41, 0x81, 0xEB, 0x10, 0x00, 0x00, 0x00]
    );
    assert_eq!(
        asm.cmp_bytes(Reg16::R8W, Immediate::Unsigned(0xABCD)).unwrap(),
        [0x66, 0x41, 0x81, 0xF8, 0xCD, 0xAB]
    );
    assert_eq!(
        asm.xor_bytes(Reg8::DIL, Immediate::Unsigned(0x55)).unwrap(),
        [0x40, 0x80, 0xF7, 0x55]
    );
    assert_eq!(asm.and_bytes(Reg8::AL, Immediate::Unsigned(0x0F)).unwrap(), [0x80, 0xE0, 0x0F]);

    // 64-bit signed i32 boundaries (i32::MAX, -1, i32::MIN, and 1 past each bound)
    assert_eq!(
        asm.add_bytes(Reg64::RAX, Immediate::Unsigned(i32::MAX as u64)).unwrap(),
        [0x48, 0x81, 0xC0, 0xFF, 0xFF, 0xFF, 0x7F]
    );
    assert_eq!(
        asm.sub_bytes(Reg64::RAX, Immediate::Unsigned((-1_i64) as u64)).unwrap(),
        [0x48, 0x81, 0xE8, 0xFF, 0xFF, 0xFF, 0xFF]
    );
    assert_eq!(
        asm.cmp_bytes(Reg64::RAX, Immediate::Unsigned((i32::MIN as i64) as u64)).unwrap(),
        [0x48, 0x81, 0xF8, 0x00, 0x00, 0x00, 0x80]
    );
    assert_eq!(
        asm.cmp_bytes(Reg64::RAX, Immediate::Unsigned(((i32::MIN as i64) - 1) as u64)),
        Err(AsmError::ImmediateOutOfRange {
            size: OperandSize::Bit64,
            value: Immediate::Unsigned(((i32::MIN as i64) - 1) as u64),
        })
    );
}

#[test]
fn test_all_alu_mem() {
    let asm = Assembler::x86_64();
    // mem <- reg and reg <- mem across OR, ADC, SBB, AND, SUB, XOR, CMP
    assert_eq!(
        asm.or_bytes(Reg16::R10W, Memory::reg(Reg64::RAX, OperandSize::Bit16)).unwrap(),
        [0x66, 0x44, 0x0B, 0x10]
    );
    assert_eq!(
        asm.adc_bytes(Reg64::R8, Memory::reg(Reg64::R13, OperandSize::Bit64)).unwrap(),
        [0x4D, 0x13, 0x45, 0x00]
    );
    assert_eq!(
        asm.sbb_bytes(Memory::reg(Reg64::RSP, OperandSize::Bit32), Reg32::EBX).unwrap(),
        [0x19, 0x1C, 0x24]
    );
    assert_eq!(
        asm.and_bytes(Memory::addr(0x402000, OperandSize::Bit64), Reg64::RCX).unwrap(),
        [0x48, 0x21, 0x0C, 0x25, 0x00, 0x20, 0x40, 0x00]
    );
    assert_eq!(
        asm.sub_bytes(Reg64::R14, Memory::reg(Reg64::R12, OperandSize::Bit64)).unwrap(),
        [0x4D, 0x2B, 0x34, 0x24]
    );
    assert_eq!(
        asm.xor_bytes(Memory::reg(Reg64::RBP, OperandSize::Bit32), Reg32::R15D).unwrap(),
        [0x44, 0x31, 0x7D, 0x00]
    );
    assert_eq!(
        asm.cmp_bytes(Reg8::R11B, Memory::reg(Reg64::R12, OperandSize::Bit8)).unwrap(),
        [0x45, 0x3A, 0x1C, 0x24]
    );
    assert_eq!(
        asm.cmp_bytes(Memory::reg(Reg64::RSP, OperandSize::Bit8), Reg8::SPL).unwrap(),
        [0x40, 0x38, 0x24, 0x24]
    );

    // 8-bit mem <- imm with /4..=/7 MUST NOT emit a 0x40 REX byte
    assert_eq!(
        asm.and_bytes(Memory::reg(Reg64::RAX, OperandSize::Bit8), Immediate::Unsigned(0x0F))
            .unwrap(),
        [0x80, 0x20, 0x0F]
    );
    assert_eq!(
        asm.sub_bytes(Memory::reg(Reg64::RAX, OperandSize::Bit8), Immediate::Unsigned(0x01))
            .unwrap(),
        [0x80, 0x28, 0x01]
    );
    assert_eq!(
        asm.xor_bytes(Memory::reg(Reg64::RAX, OperandSize::Bit8), Immediate::Unsigned(0x01))
            .unwrap(),
        [0x80, 0x30, 0x01]
    );
    assert_eq!(
        asm.cmp_bytes(Memory::reg(Reg64::RAX, OperandSize::Bit8), Immediate::Unsigned(0x01))
            .unwrap(),
        [0x80, 0x38, 0x01]
    );

    // 64-bit / 32-bit / 16-bit mem <- imm
    assert_eq!(
        asm.sub_bytes(
            Memory::reg(Reg64::R11, OperandSize::Bit64),
            Immediate::Unsigned((i32::MIN as i64) as u64)
        )
        .unwrap(),
        [0x49, 0x81, 0x2B, 0x00, 0x00, 0x00, 0x80]
    );
    assert_eq!(
        asm.xor_bytes(
            Memory::reg(Reg64::R12, OperandSize::Bit32),
            Immediate::Unsigned(0xDEAD_BEEF)
        )
        .unwrap(),
        [0x41, 0x81, 0x34, 0x24, 0xEF, 0xBE, 0xAD, 0xDE]
    );
    assert_eq!(
        asm.cmp_bytes(Memory::addr(0x401000, OperandSize::Bit16), Immediate::Unsigned(0x1234))
            .unwrap(),
        [0x66, 0x81, 0x3C, 0x25, 0x00, 0x10, 0x40, 0x00, 0x34, 0x12]
    );
}

#[test]
fn test_error_cases() {
    let asm = Assembler::x86_64();
    // Size mismatches
    assert_eq!(
        asm.sub_bytes(Reg16::AX, Reg8::AL),
        Err(AsmError::SizeMismatch { dst: OperandSize::Bit16, src: OperandSize::Bit8 })
    );
    assert_eq!(
        asm.xor_bytes(Memory::reg(Reg64::RAX, OperandSize::Bit8), Reg16::AX),
        Err(AsmError::SizeMismatch { dst: OperandSize::Bit8, src: OperandSize::Bit16 })
    );
    assert_eq!(
        asm.cmp_bytes(Reg64::RAX, Memory::reg(Reg64::RBX, OperandSize::Bit32)),
        Err(AsmError::SizeMismatch { dst: OperandSize::Bit64, src: OperandSize::Bit32 })
    );

    // Immediate bounds for Bit8, Bit16, Bit32, Bit64
    assert_eq!(
        asm.or_bytes(Reg8::AL, Immediate::Unsigned(0x100)),
        Err(AsmError::ImmediateOutOfRange {
            size: OperandSize::Bit8,
            value: Immediate::Unsigned(0x100)
        })
    );
    assert_eq!(
        asm.and_bytes(Reg16::AX, Immediate::Unsigned(0x1_0000)),
        Err(AsmError::ImmediateOutOfRange {
            size: OperandSize::Bit16,
            value: Immediate::Unsigned(0x1_0000)
        })
    );
    assert_eq!(
        asm.adc_bytes(Reg32::EAX, Immediate::Unsigned(0x1_0000_0000)),
        Err(AsmError::ImmediateOutOfRange {
            size: OperandSize::Bit32,
            value: Immediate::Unsigned(0x1_0000_0000)
        })
    );
    assert_eq!(
        asm.sbb_bytes(Memory::reg(Reg64::RAX, OperandSize::Bit16), Immediate::Unsigned(0x1_0000)),
        Err(AsmError::ImmediateOutOfRange {
            size: OperandSize::Bit16,
            value: Immediate::Unsigned(0x1_0000)
        })
    );

    // Invalid operand combinations (Imm as dst, Mem->Mem)
    assert_eq!(
        asm.mov_bytes(Immediate::Unsigned(0x1), Reg64::RAX),
        Err(AsmError::UnsupportedOperands {
            dst: Operand::Imm(Immediate::Unsigned(0x1)),
            src: Operand::from(Reg64::RAX),
        })
    );
    assert_eq!(
        asm.add_bytes(Immediate::Unsigned(0x1), Memory::reg(Reg64::RAX, OperandSize::Bit64)),
        Err(AsmError::UnsupportedOperands {
            dst: Operand::Imm(Immediate::Unsigned(0x1)),
            src: Operand::Mem(Memory::reg(Reg64::RAX, OperandSize::Bit64)),
        })
    );
    assert_eq!(
        asm.sub_bytes(Immediate::Unsigned(0x1), Immediate::Unsigned(0x2)),
        Err(AsmError::UnsupportedOperands {
            dst: Operand::Imm(Immediate::Unsigned(0x1)),
            src: Operand::Imm(Immediate::Unsigned(0x2)),
        })
    );
    assert_eq!(
        asm.cmp_bytes(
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
    let asm = Assembler::x86_64();
    assert_eq!(
        asm.add_bytes(Reg64::RAX, Immediate::Signed(-1)).unwrap(),
        [0x48, 0x81, 0xC0, 0xFF, 0xFF, 0xFF, 0xFF]
    );
    assert_eq!(
        asm.add_bytes(Reg32::EAX, Immediate::Signed(-1)).unwrap(),
        [0x81, 0xC0, 0xFF, 0xFF, 0xFF, 0xFF]
    );
    assert_eq!(
        asm.sub_bytes(Reg16::AX, Immediate::Signed(-2)).unwrap(),
        [0x66, 0x81, 0xE8, 0xFE, 0xFF]
    );
    assert_eq!(asm.mov_bytes(Reg8::AL, Immediate::Signed(-1)).unwrap(), [0xB0, 0xFF]);
    assert_eq!(asm.mov_bytes(Reg8::SIL, Immediate::Signed(-128)).unwrap(), [0x40, 0xB6, 0x80]);
    assert_eq!(
        asm.mov_bytes(Reg64::RAX, Immediate::Signed(i64::MIN)).unwrap(),
        [0x48, 0xB8, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x80]
    );
    assert_eq!(
        asm.add_bytes(Memory::reg(Reg64::RAX, OperandSize::Bit8), Immediate::Signed(-5)).unwrap(),
        [0x80, 0x00, 0xFB]
    );

    assert_eq!(
        asm.add_bytes(Reg8::AL, Immediate::Signed(-129)),
        Err(AsmError::ImmediateOutOfRange {
            size: OperandSize::Bit8,
            value: Immediate::Signed(-129),
        })
    );
    assert_eq!(
        asm.mov_bytes(Reg16::AX, Immediate::Signed(i16::MIN as i64 - 1)),
        Err(AsmError::ImmediateOutOfRange {
            size: OperandSize::Bit16,
            value: Immediate::Signed(i16::MIN as i64 - 1),
        })
    );
    assert_eq!(
        asm.sub_bytes(Reg32::EAX, Immediate::Signed(i32::MIN as i64 - 1)),
        Err(AsmError::ImmediateOutOfRange {
            size: OperandSize::Bit32,
            value: Immediate::Signed(i32::MIN as i64 - 1),
        })
    );
    assert_eq!(
        asm.add_bytes(Reg64::RAX, Immediate::Signed(i32::MIN as i64 - 1)),
        Err(AsmError::ImmediateOutOfRange {
            size: OperandSize::Bit64,
            value: Immediate::Signed(i32::MIN as i64 - 1),
        })
    );
}

#[test]
fn test_x64_addr32_prefix() {
    let asm = Assembler::x86_64();
    assert_eq!(
        asm.mov_bytes(Reg64::RAX, Memory::reg(Reg32::EAX, OperandSize::Bit64)).unwrap(),
        [0x67, 0x48, 0x8B, 0x00]
    );
    assert_eq!(
        asm.mov_bytes(Memory::reg(Reg32::R8D, OperandSize::Bit16), Reg16::R9W).unwrap(),
        [0x67, 0x66, 0x45, 0x89, 0x08]
    );
    assert_eq!(
        asm.mov_bytes(Memory::reg(Reg32::R12D, OperandSize::Bit32), Reg32::EAX).unwrap(),
        [0x67, 0x41, 0x89, 0x04, 0x24]
    );
    assert_eq!(
        asm.mov_bytes(Reg64::RAX, Memory::reg(Reg32::EBP, OperandSize::Bit64)).unwrap(),
        [0x67, 0x48, 0x8B, 0x45, 0x00]
    );
    assert_eq!(
        asm.mov_bytes(Reg64::RAX, Memory::reg(Reg16::AX, OperandSize::Bit64)),
        Err(AsmError::UnsupportedInMode {
            arch: Arch::X86_64,
            operand: Operand::Mem(Memory::reg(Reg16::AX, OperandSize::Bit64)),
        })
    );
    assert_eq!(
        asm.mov_bytes(Reg64::RAX, Memory::reg(Reg8::AL, OperandSize::Bit64)),
        Err(AsmError::UnsupportedInMode {
            arch: Arch::X86_64,
            operand: Operand::Mem(Memory::reg(Reg8::AL, OperandSize::Bit64)),
        })
    );
}

#[test]
fn test_x86_mode() {
    let asm = Assembler::x86();
    assert_eq!(asm.mov_bytes(Reg32::EAX, Reg32::EBX).unwrap(), [0x89, 0xD8]);
    assert_eq!(asm.mov_bytes(Reg16::AX, Reg16::BX).unwrap(), [0x66, 0x89, 0xD8]);
    assert_eq!(asm.mov_bytes(Reg8::AL, Reg8::BL).unwrap(), [0x88, 0xD8]);
    assert_eq!(
        asm.mov_bytes(Reg32::EBX, Memory::addr(0x401000, OperandSize::Bit32)).unwrap(),
        [0x8B, 0x1D, 0x00, 0x10, 0x40, 0x00]
    );
    assert_eq!(
        asm.mov_bytes(Memory::reg(Reg32::ESP, OperandSize::Bit32), Reg32::EAX).unwrap(),
        [0x89, 0x04, 0x24]
    );
    assert_eq!(
        asm.mov_bytes(Reg32::EAX, Memory::reg(Reg32::EBP, OperandSize::Bit32)).unwrap(),
        [0x8B, 0x45, 0x00]
    );
    assert_eq!(
        asm.mov_bytes(Memory::addr(0x401000, OperandSize::Bit32), Immediate::Unsigned(0x1))
            .unwrap(),
        [0xC7, 0x05, 0x00, 0x10, 0x40, 0x00, 0x01, 0x00, 0x00, 0x00]
    );
    assert_eq!(
        asm.add_bytes(Reg32::EAX, Immediate::Signed(-1)).unwrap(),
        [0x81, 0xC0, 0xFF, 0xFF, 0xFF, 0xFF]
    );
    assert_eq!(
        asm.sub_bytes(Memory::addr(0x401000, OperandSize::Bit16), Reg16::CX).unwrap(),
        [0x66, 0x29, 0x0D, 0x00, 0x10, 0x40, 0x00]
    );
    assert_eq!(
        asm.xor_bytes(Memory::reg(Reg32::EDI, OperandSize::Bit8), Immediate::Unsigned(0x55))
            .unwrap(),
        [0x80, 0x37, 0x55]
    );
}

#[test]
fn test_x86_mode_errors() {
    let asm = Assembler::x86();
    assert_eq!(
        asm.mov_bytes(Reg64::RAX, Reg64::RBX),
        Err(AsmError::UnsupportedInMode { arch: Arch::X86, operand: Operand::from(Reg64::RAX) })
    );
    assert_eq!(
        asm.add_bytes(Reg32::EAX, Reg32::R8D),
        Err(AsmError::UnsupportedInMode { arch: Arch::X86, operand: Operand::from(Reg32::R8D) })
    );
    assert_eq!(
        asm.mov_bytes(Reg16::R8W, Reg16::AX),
        Err(AsmError::UnsupportedInMode { arch: Arch::X86, operand: Operand::from(Reg16::R8W) })
    );
    assert_eq!(
        asm.mov_bytes(Reg8::R8B, Reg8::AL),
        Err(AsmError::UnsupportedInMode { arch: Arch::X86, operand: Operand::from(Reg8::R8B) })
    );
    assert_eq!(
        asm.mov_bytes(Reg8::SIL, Reg8::AL),
        Err(AsmError::UnsupportedInMode { arch: Arch::X86, operand: Operand::from(Reg8::SIL) })
    );
    assert_eq!(
        asm.mov_bytes(Memory::addr(0x401000, OperandSize::Bit64), Immediate::Unsigned(0x1)),
        Err(AsmError::UnsupportedInMode {
            arch: Arch::X86,
            operand: Operand::Mem(Memory::addr(0x401000, OperandSize::Bit64)),
        })
    );
    assert_eq!(
        asm.mov_bytes(Reg32::EAX, Memory::reg(Reg64::RAX, OperandSize::Bit32)),
        Err(AsmError::UnsupportedInMode {
            arch: Arch::X86,
            operand: Operand::Mem(Memory::reg(Reg64::RAX, OperandSize::Bit32)),
        })
    );
    assert_eq!(
        asm.mov_bytes(Reg32::EAX, Memory::reg(Reg32::R8D, OperandSize::Bit32)),
        Err(AsmError::UnsupportedInMode {
            arch: Arch::X86,
            operand: Operand::Mem(Memory::reg(Reg32::R8D, OperandSize::Bit32)),
        })
    );
    assert_eq!(
        asm.mov_bytes(Reg32::EAX, Memory::reg(Reg16::AX, OperandSize::Bit32)),
        Err(AsmError::UnsupportedInMode {
            arch: Arch::X86,
            operand: Operand::Mem(Memory::reg(Reg16::AX, OperandSize::Bit32)),
        })
    );
}

#[test]
fn test_x86_alu_and_mem() {
    let asm = Assembler::x86();

    // reg, reg across ALU ops & widths
    assert_eq!(asm.or_bytes(Reg32::ECX, Reg32::EDX).unwrap(), [0x09, 0xD1]);
    assert_eq!(asm.adc_bytes(Reg16::AX, Reg16::BX).unwrap(), [0x66, 0x11, 0xD8]);
    assert_eq!(asm.sbb_bytes(Reg8::CL, Reg8::DL).unwrap(), [0x18, 0xD1]);
    assert_eq!(asm.and_bytes(Reg32::ESI, Reg32::EDI).unwrap(), [0x21, 0xFE]);
    assert_eq!(asm.xor_bytes(Reg32::EDI, Reg32::EDI).unwrap(), [0x31, 0xFF]);
    assert_eq!(asm.cmp_bytes(Reg32::EAX, Reg32::ESP).unwrap(), [0x39, 0xE0]);

    // reg, imm in 32-bit mode
    assert_eq!(
        asm.sub_bytes(Reg32::ESP, Immediate::Unsigned(0x20)).unwrap(),
        [0x81, 0xEC, 0x20, 0x00, 0x00, 0x00]
    );
    assert_eq!(
        asm.cmp_bytes(Reg16::AX, Immediate::Unsigned(0x1234)).unwrap(),
        [0x66, 0x81, 0xF8, 0x34, 0x12]
    );
    assert_eq!(asm.and_bytes(Reg8::AL, Immediate::Unsigned(0x0F)).unwrap(), [0x80, 0xE0, 0x0F]);
    assert_eq!(
        asm.or_bytes(Reg32::EAX, Immediate::Signed(-1)).unwrap(),
        [0x81, 0xC8, 0xFF, 0xFF, 0xFF, 0xFF]
    );

    // mem, reg and reg, mem across [ESP], [EBP], and [Addr32]
    assert_eq!(
        asm.adc_bytes(Reg32::EAX, Memory::reg(Reg32::EBP, OperandSize::Bit32)).unwrap(),
        [0x13, 0x45, 0x00]
    );
    assert_eq!(
        asm.sbb_bytes(Memory::addr(0x402000, OperandSize::Bit16), Reg16::DX).unwrap(),
        [0x66, 0x19, 0x15, 0x00, 0x20, 0x40, 0x00]
    );
    assert_eq!(
        asm.cmp_bytes(Reg8::BL, Memory::reg(Reg32::ESP, OperandSize::Bit8)).unwrap(),
        [0x3A, 0x1C, 0x24]
    );
    assert_eq!(
        asm.or_bytes(Memory::reg(Reg32::EBP, OperandSize::Bit8), Reg8::CL).unwrap(),
        [0x08, 0x4D, 0x00]
    );
    assert_eq!(
        asm.and_bytes(Reg16::CX, Memory::addr(0x401000, OperandSize::Bit16)).unwrap(),
        [0x66, 0x23, 0x0D, 0x00, 0x10, 0x40, 0x00]
    );

    // mem, imm in 32-bit mode
    assert_eq!(
        asm.add_bytes(Memory::reg(Reg32::ESP, OperandSize::Bit32), Immediate::Unsigned(4)).unwrap(),
        [0x81, 0x04, 0x24, 0x04, 0x00, 0x00, 0x00]
    );
    assert_eq!(
        asm.sub_bytes(Memory::reg(Reg32::EBP, OperandSize::Bit16), Immediate::Unsigned(2)).unwrap(),
        [0x66, 0x81, 0x6D, 0x00, 0x02, 0x00]
    );
    assert_eq!(
        asm.cmp_bytes(Memory::addr(0x401000, OperandSize::Bit8), Immediate::Signed(-1)).unwrap(),
        [0x80, 0x3D, 0x00, 0x10, 0x40, 0x00, 0xFF]
    );
    assert_eq!(
        asm.xor_bytes(Memory::addr(0x402000, OperandSize::Bit32), Immediate::Signed(-1)).unwrap(),
        [0x81, 0x35, 0x00, 0x20, 0x40, 0x00, 0xFF, 0xFF, 0xFF, 0xFF]
    );

    // 32-bit error checks
    assert_eq!(
        asm.add_bytes(Reg32::EAX, Reg16::BX),
        Err(AsmError::SizeMismatch { dst: OperandSize::Bit32, src: OperandSize::Bit16 })
    );
    assert_eq!(
        asm.mov_bytes(Reg8::AL, Reg8::DIL),
        Err(AsmError::UnsupportedInMode { arch: Arch::X86, operand: Operand::from(Reg8::DIL) })
    );
    assert_eq!(
        asm.mov_bytes(Reg32::EAX, Memory::reg(Reg8::AL, OperandSize::Bit32)),
        Err(AsmError::UnsupportedInMode {
            arch: Arch::X86,
            operand: Operand::Mem(Memory::reg(Reg8::AL, OperandSize::Bit32)),
        })
    );
}

#[test]
fn test_signed_immediates_extended() {
    let asm64 = Assembler::x86_64();
    let asm32 = Assembler::x86();

    // Exact signed min/max bounds for Bit8, Bit16, Bit32, Bit64
    assert_eq!(asm32.mov_bytes(Reg8::AL, Immediate::Signed(i8::MIN as i64)).unwrap(), [0xB0, 0x80]);
    assert_eq!(asm32.mov_bytes(Reg8::AL, Immediate::Signed(i8::MAX as i64)).unwrap(), [0xB0, 0x7F]);
    assert_eq!(
        asm32.mov_bytes(Reg16::AX, Immediate::Signed(i16::MIN as i64)).unwrap(),
        [0x66, 0xB8, 0x00, 0x80]
    );
    assert_eq!(
        asm32.mov_bytes(Reg16::AX, Immediate::Signed(i16::MAX as i64)).unwrap(),
        [0x66, 0xB8, 0xFF, 0x7F]
    );
    assert_eq!(
        asm32.mov_bytes(Reg32::EAX, Immediate::Signed(i32::MIN as i64)).unwrap(),
        [0xB8, 0x00, 0x00, 0x00, 0x80]
    );
    assert_eq!(
        asm32.mov_bytes(Reg32::EAX, Immediate::Signed(i32::MAX as i64)).unwrap(),
        [0xB8, 0xFF, 0xFF, 0xFF, 0x7F]
    );
    assert_eq!(
        asm64.mov_bytes(Reg64::RAX, Immediate::Signed(i64::MAX)).unwrap(),
        [0x48, 0xB8, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x7F]
    );
    assert_eq!(
        asm64.mov_bytes(Reg64::RAX, Immediate::Signed(-1)).unwrap(),
        [0x48, 0xB8, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]
    );

    // Positive overflow past signed MAX (i8::MAX + 1, i16::MAX + 1, i32::MAX + 1)
    assert_eq!(
        asm32.add_bytes(Reg8::AL, Immediate::Signed(i8::MAX as i64 + 1)),
        Err(AsmError::ImmediateOutOfRange {
            size: OperandSize::Bit8,
            value: Immediate::Signed(128),
        })
    );
    assert_eq!(
        asm32.mov_bytes(Reg16::AX, Immediate::Signed(i16::MAX as i64 + 1)),
        Err(AsmError::ImmediateOutOfRange {
            size: OperandSize::Bit16,
            value: Immediate::Signed(32768),
        })
    );
    assert_eq!(
        asm32.sub_bytes(Reg32::EAX, Immediate::Signed(i32::MAX as i64 + 1)),
        Err(AsmError::ImmediateOutOfRange {
            size: OperandSize::Bit32,
            value: Immediate::Signed(i32::MAX as i64 + 1),
        })
    );
    assert_eq!(
        asm64.add_bytes(Reg64::RAX, Immediate::Signed(i32::MAX as i64 + 1)),
        Err(AsmError::ImmediateOutOfRange {
            size: OperandSize::Bit64,
            value: Immediate::Signed(i32::MAX as i64 + 1),
        })
    );
    assert_eq!(
        asm64.mov_bytes(Memory::reg(Reg64::RAX, OperandSize::Bit64), Immediate::Signed(i64::MIN)),
        Err(AsmError::ImmediateOutOfRange {
            size: OperandSize::Bit64,
            value: Immediate::Signed(i64::MIN),
        })
    );

    // Negative immediates with memory operands in X86 and X86_64
    assert_eq!(
        asm64
            .mov_bytes(Memory::reg(Reg64::RSP, OperandSize::Bit64), Immediate::Signed(-1))
            .unwrap(),
        [0x48, 0xC7, 0x04, 0x24, 0xFF, 0xFF, 0xFF, 0xFF]
    );
    assert_eq!(
        asm32
            .mov_bytes(Memory::reg(Reg32::EBP, OperandSize::Bit32), Immediate::Signed(-100))
            .unwrap(),
        [0xC7, 0x45, 0x00, 0x9C, 0xFF, 0xFF, 0xFF]
    );
    assert_eq!(
        asm64
            .cmp_bytes(
                Memory::addr(0x401000, OperandSize::Bit16),
                Immediate::Signed(i16::MIN as i64)
            )
            .unwrap(),
        [0x66, 0x81, 0x3C, 0x25, 0x00, 0x10, 0x40, 0x00, 0x00, 0x80]
    );
    assert_eq!(
        asm64
            .sbb_bytes(
                Memory::reg(Reg64::R12, OperandSize::Bit8),
                Immediate::Signed(i8::MIN as i64)
            )
            .unwrap(),
        [0x41, 0x80, 0x1C, 0x24, 0x80]
    );
}

#[test]
fn test_nop_retn_and_test() {
    let asm64 = Assembler::x86_64();
    let asm32 = Assembler::x86();

    assert_eq!(asm64.nop_bytes().unwrap(), [0x90]);
    assert_eq!(asm32.nop_bytes().unwrap(), [0x90]);

    assert_eq!(asm64.retn_bytes(None).unwrap(), [0xC3]);
    assert_eq!(asm32.retn_bytes(None).unwrap(), [0xC3]);
    assert_eq!(asm64.retn_bytes(Some(0x10)).unwrap(), [0xC2, 0x10, 0x00]);
    assert_eq!(asm32.retn_bytes(Some(0x0C)).unwrap(), [0xC2, 0x0C, 0x00]);

    // test reg, reg & test mem, reg & test reg, mem & test reg/mem, imm
    assert_eq!(asm64.test_bytes(Reg64::RAX, Reg64::RAX).unwrap(), [0x48, 0x85, 0xC0]);
    assert_eq!(asm64.test_bytes(Reg32::R8D, Reg32::R9D).unwrap(), [0x45, 0x85, 0xC8]);
    assert_eq!(asm32.test_bytes(Reg16::AX, Reg16::BX).unwrap(), [0x66, 0x85, 0xD8]);
    assert_eq!(asm64.test_bytes(Reg8::SIL, Reg8::AL).unwrap(), [0x40, 0x84, 0xC6]);
    assert_eq!(
        asm64.test_bytes(Reg64::RAX, Memory::reg(Reg64::RBX, OperandSize::Bit64)).unwrap(),
        [0x48, 0x85, 0x03]
    );
    assert_eq!(
        asm64.test_bytes(Memory::reg(Reg64::RBX, OperandSize::Bit64), Reg64::RAX).unwrap(),
        [0x48, 0x85, 0x03]
    );
    assert_eq!(
        asm32
            .test_bytes(Memory::reg(Reg32::ESP, OperandSize::Bit8), Immediate::Unsigned(0x80))
            .unwrap(),
        [0xF6, 0x04, 0x24, 0x80]
    );
    assert_eq!(
        asm64.test_bytes(Reg64::RAX, Immediate::Signed(-1)).unwrap(),
        [0x48, 0xF7, 0xC0, 0xFF, 0xFF, 0xFF, 0xFF]
    );
}

#[test]
fn test_push_pop() {
    let asm64 = Assembler::x86_64();
    let asm32 = Assembler::x86();

    // Register push/pop in x86_64 (no REX.W!)
    assert_eq!(asm64.push_bytes(Reg64::RAX).unwrap(), [0x50]);
    assert_eq!(asm64.push_bytes(Reg64::R8).unwrap(), [0x41, 0x50]);
    assert_eq!(asm64.push_bytes(Reg16::BX).unwrap(), [0x66, 0x53]);
    assert_eq!(asm64.pop_bytes(Reg64::RAX).unwrap(), [0x58]);
    assert_eq!(asm64.pop_bytes(Reg64::R12).unwrap(), [0x41, 0x5C]);
    assert_eq!(asm64.pop_bytes(Reg16::R15W).unwrap(), [0x66, 0x41, 0x5F]);

    // Register push/pop in 32-bit x86
    assert_eq!(asm32.push_bytes(Reg32::EAX).unwrap(), [0x50]);
    assert_eq!(asm32.push_bytes(Reg16::AX).unwrap(), [0x66, 0x50]);
    assert_eq!(asm32.pop_bytes(Reg32::EAX).unwrap(), [0x58]);

    // Memory push/pop (no REX.W!)
    assert_eq!(
        asm64.push_bytes(Memory::reg(Reg64::RAX, OperandSize::Bit64)).unwrap(),
        [0xFF, 0x30]
    );
    assert_eq!(
        asm64.push_bytes(Memory::reg(Reg64::RAX, OperandSize::Bit16)).unwrap(),
        [0x66, 0xFF, 0x30]
    );
    assert_eq!(
        asm64.push_bytes(Memory::reg(Reg64::R12, OperandSize::Bit64)).unwrap(),
        [0x41, 0xFF, 0x34, 0x24]
    );
    assert_eq!(
        asm64.pop_bytes(Memory::reg(Reg64::RBP, OperandSize::Bit64)).unwrap(),
        [0x8F, 0x45, 0x00]
    );
    assert_eq!(
        asm64.pop_bytes(Memory::reg(Reg64::R8, OperandSize::Bit16)).unwrap(),
        [0x66, 0x41, 0x8F, 0x00]
    );
    assert_eq!(
        asm32.push_bytes(Memory::reg(Reg32::ESP, OperandSize::Bit32)).unwrap(),
        [0xFF, 0x34, 0x24]
    );
    assert_eq!(
        asm32.pop_bytes(Memory::addr(0x401000, OperandSize::Bit32)).unwrap(),
        [0x8F, 0x05, 0x00, 0x10, 0x40, 0x00]
    );

    // Immediate push (0x6A for signed i8 vs 0x68 for imm32)
    assert_eq!(asm64.push_bytes(Immediate::Unsigned(127)).unwrap(), [0x6A, 0x7F]);
    assert_eq!(asm64.push_bytes(Immediate::Signed(-128)).unwrap(), [0x6A, 0x80]);
    assert_eq!(asm64.push_bytes(Immediate::Unsigned(128)).unwrap(), [0x68, 0x80, 0x00, 0x00, 0x00]);
    assert_eq!(
        asm64.push_bytes(Immediate::Unsigned(0x12345678)).unwrap(),
        [0x68, 0x78, 0x56, 0x34, 0x12]
    );
    assert_eq!(
        asm32.push_bytes(Immediate::Unsigned(0x8000_0000)).unwrap(),
        [0x68, 0x00, 0x00, 0x00, 0x80]
    );

    // Error cases
    assert_eq!(
        asm64.push_bytes(Immediate::Unsigned(0x8000_0000)),
        Err(AsmError::ImmediateOutOfRange {
            size: OperandSize::Bit64,
            value: Immediate::Unsigned(0x8000_0000),
        })
    );
    assert_eq!(
        asm64.pop_bytes(Immediate::Unsigned(1)),
        Err(AsmError::UnsupportedOperand { operand: Operand::Imm(Immediate::Unsigned(1)) })
    );
    assert_eq!(
        asm64.push_bytes(Reg8::AL),
        Err(AsmError::UnsupportedOperand { operand: Operand::from(Reg8::AL) })
    );
    assert_eq!(
        asm64.push_bytes(Reg32::EAX),
        Err(AsmError::UnsupportedInMode { arch: Arch::X86_64, operand: Operand::from(Reg32::EAX) })
    );
    assert_eq!(
        asm32.pop_bytes(Reg64::RAX),
        Err(AsmError::UnsupportedInMode { arch: Arch::X86, operand: Operand::from(Reg64::RAX) })
    );
}

#[test]
fn test_movups() {
    let asm64 = Assembler::x86_64();
    let asm32 = Assembler::x86();

    // xmm, xmm
    assert_eq!(asm64.movups_bytes(RegXmm::XMM0, RegXmm::XMM1).unwrap(), [0x0F, 0x10, 0xC1]);
    assert_eq!(asm64.movups_bytes(RegXmm::XMM0, RegXmm::XMM8).unwrap(), [0x41, 0x0F, 0x10, 0xC0]);
    assert_eq!(asm64.movups_bytes(RegXmm::XMM8, RegXmm::XMM0).unwrap(), [0x44, 0x0F, 0x10, 0xC0]);
    assert_eq!(asm64.movups_bytes(RegXmm::XMM8, RegXmm::XMM15).unwrap(), [0x45, 0x0F, 0x10, 0xC7]);
    assert_eq!(asm32.movups_bytes(RegXmm::XMM0, RegXmm::XMM1).unwrap(), [0x0F, 0x10, 0xC1]);

    // xmm <-> mem in x86_64
    assert_eq!(
        asm64.movups_bytes(RegXmm::XMM0, Memory::reg(Reg64::RAX, OperandSize::Bit128)).unwrap(),
        [0x0F, 0x10, 0x00]
    );
    assert_eq!(
        asm64.movups_bytes(Memory::reg(Reg64::RAX, OperandSize::Bit128), RegXmm::XMM0).unwrap(),
        [0x0F, 0x11, 0x00]
    );
    assert_eq!(
        asm64.movups_bytes(RegXmm::XMM8, Memory::reg(Reg64::RSP, OperandSize::Bit128)).unwrap(),
        [0x44, 0x0F, 0x10, 0x04, 0x24]
    );
    assert_eq!(
        asm64.movups_bytes(Memory::reg(Reg64::R12, OperandSize::Bit128), RegXmm::XMM9).unwrap(),
        [0x45, 0x0F, 0x11, 0x0C, 0x24]
    );
    assert_eq!(
        asm64.movups_bytes(RegXmm::XMM7, Memory::reg(Reg32::EBP, OperandSize::Bit128)).unwrap(),
        [0x67, 0x0F, 0x10, 0x7D, 0x00]
    );
    assert_eq!(
        asm64.movups_bytes(RegXmm::XMM0, Memory::addr(0x401000, OperandSize::Bit128)).unwrap(),
        [0x0F, 0x10, 0x04, 0x25, 0x00, 0x10, 0x40, 0x00]
    );

    // xmm <-> mem in 32-bit x86
    assert_eq!(
        asm32.movups_bytes(RegXmm::XMM0, Memory::reg(Reg32::ESP, OperandSize::Bit128)).unwrap(),
        [0x0F, 0x10, 0x04, 0x24]
    );
    assert_eq!(
        asm32.movups_bytes(Memory::addr(0x401000, OperandSize::Bit128), RegXmm::XMM7).unwrap(),
        [0x0F, 0x11, 0x3D, 0x00, 0x10, 0x40, 0x00]
    );

    // Error cases (XMM8+ in x86, GPRs in movups, XMM in mov/add/push, size mismatch)
    assert_eq!(
        asm32.movups_bytes(RegXmm::XMM8, RegXmm::XMM0),
        Err(AsmError::UnsupportedInMode { arch: Arch::X86, operand: Operand::from(RegXmm::XMM8) })
    );
    assert_eq!(
        asm64.movups_bytes(Reg64::RAX, Reg64::RBX),
        Err(AsmError::UnsupportedOperand { operand: Operand::from(Reg64::RAX) })
    );
    assert_eq!(
        asm64.movups_bytes(RegXmm::XMM0, Memory::reg(Reg64::RAX, OperandSize::Bit64)),
        Err(AsmError::SizeMismatch { dst: OperandSize::Bit128, src: OperandSize::Bit64 })
    );
    assert_eq!(
        asm64.mov_bytes(RegXmm::XMM0, RegXmm::XMM1),
        Err(AsmError::UnsupportedOperand { operand: Operand::from(RegXmm::XMM0) })
    );
    assert_eq!(
        asm64.push_bytes(Memory::reg(Reg64::RAX, OperandSize::Bit128)),
        Err(AsmError::UnsupportedOperand {
            operand: Operand::Mem(Memory::reg(Reg64::RAX, OperandSize::Bit128)),
        })
    );
}

#[test]
fn test_push_pop_xmm() {
    let asm64 = Assembler::x86_64();
    let asm32 = Assembler::x86();

    // x86_64: sub rsp, 16 + movups [rsp], xmm0
    assert_eq!(
        asm64.push_bytes(RegXmm::XMM0).unwrap(),
        [0x48, 0x81, 0xEC, 0x10, 0x00, 0x00, 0x00, 0x0F, 0x11, 0x04, 0x24]
    );
    // x86_64: movups xmm8, [rsp] + add rsp, 16
    assert_eq!(
        asm64.pop_bytes(RegXmm::XMM8).unwrap(),
        [0x44, 0x0F, 0x10, 0x04, 0x24, 0x48, 0x81, 0xC4, 0x10, 0x00, 0x00, 0x00]
    );

    // x86: sub esp, 16 + movups [esp], xmm0
    assert_eq!(
        asm32.push_bytes(RegXmm::XMM0).unwrap(),
        [0x81, 0xEC, 0x10, 0x00, 0x00, 0x00, 0x0F, 0x11, 0x04, 0x24]
    );
    // x86: movups xmm0, [esp] + add esp, 16
    assert_eq!(
        asm32.pop_bytes(RegXmm::XMM0).unwrap(),
        [0x0F, 0x10, 0x04, 0x24, 0x81, 0xC4, 0x10, 0x00, 0x00, 0x00]
    );

    // XMM8..XMM15 rejected in 32-bit mode
    assert_eq!(
        asm32.push_bytes(RegXmm::XMM8),
        Err(AsmError::UnsupportedInMode { arch: Arch::X86, operand: Operand::from(RegXmm::XMM8) })
    );
}

#[test]
fn test_jmp() {
    let asm64 = Assembler::x86_64();
    let asm32 = Assembler::x86();

    // Indirect reg jumps in x86_64
    assert_eq!(asm64.jmp_indirect_bytes(Reg64::RAX).unwrap(), [0xFF, 0xE0]);
    assert_eq!(asm64.jmp_indirect_bytes(Reg64::R11).unwrap(), [0x41, 0xFF, 0xE3]);

    // Indirect memory jumps in x86_64
    assert_eq!(
        asm64.jmp_indirect_bytes(Memory::reg(Reg64::RAX, OperandSize::Bit64)).unwrap(),
        [0xFF, 0x20]
    );
    assert_eq!(
        asm64.jmp_indirect_bytes(Memory::reg(Reg64::R12, OperandSize::Bit64)).unwrap(),
        [0x41, 0xFF, 0x24, 0x24]
    );
    assert_eq!(
        asm64.jmp_indirect_bytes(Memory::reg(Reg64::RBP, OperandSize::Bit64)).unwrap(),
        [0xFF, 0x65, 0x00]
    );
    assert_eq!(
        asm64.jmp_indirect_bytes(Memory::addr(0x401000, OperandSize::Bit64)).unwrap(),
        [0xFF, 0x24, 0x25, 0x00, 0x10, 0x40, 0x00]
    );
    assert_eq!(
        asm64.jmp_indirect_bytes(Memory::reg(Reg32::EAX, OperandSize::Bit64)).unwrap(),
        [0x67, 0xFF, 0x20]
    );

    assert_eq!(asm32.jmp_indirect_bytes(Reg32::EAX).unwrap(), [0xFF, 0xE0]);
    assert_eq!(asm32.jmp_indirect_bytes(Reg32::EBX).unwrap(), [0xFF, 0xE3]);
    assert_eq!(
        asm32.jmp_indirect_bytes(Memory::reg(Reg32::ESP, OperandSize::Bit32)).unwrap(),
        [0xFF, 0x24, 0x24]
    );
    assert_eq!(
        asm32.jmp_indirect_bytes(Memory::addr(0x401000, OperandSize::Bit32)).unwrap(),
        [0xFF, 0x25, 0x00, 0x10, 0x40, 0x00]
    );

    // Error cases
    assert_eq!(
        asm64.jmp_indirect_bytes(Reg32::EAX),
        Err(AsmError::UnsupportedInMode { arch: Arch::X86_64, operand: Operand::from(Reg32::EAX) })
    );
    assert_eq!(
        asm64.jmp_indirect_bytes(Reg16::AX),
        Err(AsmError::UnsupportedOperand { operand: Operand::from(Reg16::AX) })
    );
    assert_eq!(
        asm64.jmp_indirect_bytes(Memory::reg(Reg64::RAX, OperandSize::Bit32)),
        Err(AsmError::UnsupportedInMode {
            arch: Arch::X86_64,
            operand: Operand::Mem(Memory::reg(Reg64::RAX, OperandSize::Bit32)),
        })
    );
    assert_eq!(
        asm32.jmp_indirect_bytes(Reg64::RAX),
        Err(AsmError::UnsupportedInMode { arch: Arch::X86, operand: Operand::from(Reg64::RAX) })
    );
}

#[test]
fn test_jcc() {
    let asm64 = Assembler::x86_64();
    let asm32 = Assembler::x86();

    // Short (rel8) forward and backward jumps, including extremes
    assert_eq!(asm64.je_bytes(JumpOffset::Rel8(3)).unwrap(), [0x74, 0x03]);
    assert_eq!(asm64.jne_bytes(JumpOffset::Rel8(-10)).unwrap(), [0x75, 0xF6]);
    assert_eq!(asm64.jl_bytes(JumpOffset::Rel8(i8::MAX)).unwrap(), [0x7C, 0x7F]);
    assert_eq!(asm64.jg_bytes(JumpOffset::Rel8(i8::MIN)).unwrap(), [0x7F, 0x80]);
    assert_eq!(asm32.jz_bytes(JumpOffset::Rel8(0)).unwrap(), [0x74, 0x00]);

    // Near (rel32) forward and backward jumps — explicit even when fitting in i8
    assert_eq!(asm64.je_bytes(JumpOffset::Rel32(3)).unwrap(), [0x0F, 0x84, 0x03, 0x00, 0x00, 0x00]);
    assert_eq!(
        asm64.jne_bytes(JumpOffset::Rel32(-14)).unwrap(),
        [0x0F, 0x85, 0xF2, 0xFF, 0xFF, 0xFF]
    );
    assert_eq!(
        asm32.jge_bytes(JumpOffset::Rel32(0x12345678)).unwrap(),
        [0x0F, 0x8D, 0x78, 0x56, 0x34, 0x12]
    );
    assert_eq!(
        asm64.jbe_bytes(JumpOffset::Rel32(i32::MIN)).unwrap(),
        [0x0F, 0x86, 0x00, 0x00, 0x00, 0x80]
    );

    // Every Condition code in both Rel8 and Rel32 forms
    let all_conditions = [
        (Condition::Overflow, 0x0),
        (Condition::NotOverflow, 0x1),
        (Condition::Below, 0x2),
        (Condition::AboveOrEqual, 0x3),
        (Condition::Equal, 0x4),
        (Condition::NotEqual, 0x5),
        (Condition::BelowOrEqual, 0x6),
        (Condition::Above, 0x7),
        (Condition::Sign, 0x8),
        (Condition::NotSign, 0x9),
        (Condition::Parity, 0xA),
        (Condition::NotParity, 0xB),
        (Condition::Less, 0xC),
        (Condition::GreaterOrEqual, 0xD),
        (Condition::LessOrEqual, 0xE),
        (Condition::Greater, 0xF),
    ];
    for (cond, cc) in all_conditions {
        assert_eq!(asm64.jcc_bytes(cond, JumpOffset::Rel8(0x10)).unwrap(), [0x70 + cc, 0x10]);
        assert_eq!(
            asm32.jcc_bytes(cond, JumpOffset::Rel32(0x01020304)).unwrap(),
            [0x0F, 0x80 + cc, 0x04, 0x03, 0x02, 0x01]
        );
    }

    // Mnemonic aliases map to the expected condition codes
    assert_eq!(asm64.jo_bytes(JumpOffset::Rel8(1)).unwrap(), [0x70, 0x01]);
    assert_eq!(asm64.jno_bytes(JumpOffset::Rel8(1)).unwrap(), [0x71, 0x01]);
    assert_eq!(asm64.jb_bytes(JumpOffset::Rel8(1)).unwrap(), [0x72, 0x01]);
    assert_eq!(asm64.jc_bytes(JumpOffset::Rel8(1)).unwrap(), [0x72, 0x01]);
    assert_eq!(asm64.jnae_bytes(JumpOffset::Rel8(1)).unwrap(), [0x72, 0x01]);
    assert_eq!(asm64.jae_bytes(JumpOffset::Rel8(1)).unwrap(), [0x73, 0x01]);
    assert_eq!(asm64.jnb_bytes(JumpOffset::Rel8(1)).unwrap(), [0x73, 0x01]);
    assert_eq!(asm64.jnc_bytes(JumpOffset::Rel8(1)).unwrap(), [0x73, 0x01]);
    assert_eq!(asm64.jnz_bytes(JumpOffset::Rel8(1)).unwrap(), [0x75, 0x01]);
    assert_eq!(asm64.jna_bytes(JumpOffset::Rel8(1)).unwrap(), [0x76, 0x01]);
    assert_eq!(asm64.ja_bytes(JumpOffset::Rel8(1)).unwrap(), [0x77, 0x01]);
    assert_eq!(asm64.jnbe_bytes(JumpOffset::Rel8(1)).unwrap(), [0x77, 0x01]);
    assert_eq!(asm64.js_bytes(JumpOffset::Rel8(1)).unwrap(), [0x78, 0x01]);
    assert_eq!(asm64.jns_bytes(JumpOffset::Rel8(1)).unwrap(), [0x79, 0x01]);
    assert_eq!(asm64.jp_bytes(JumpOffset::Rel8(1)).unwrap(), [0x7A, 0x01]);
    assert_eq!(asm64.jpe_bytes(JumpOffset::Rel8(1)).unwrap(), [0x7A, 0x01]);
    assert_eq!(asm64.jnp_bytes(JumpOffset::Rel8(1)).unwrap(), [0x7B, 0x01]);
    assert_eq!(asm64.jpo_bytes(JumpOffset::Rel8(1)).unwrap(), [0x7B, 0x01]);
    assert_eq!(asm64.jnge_bytes(JumpOffset::Rel8(1)).unwrap(), [0x7C, 0x01]);
    assert_eq!(asm64.jnl_bytes(JumpOffset::Rel8(1)).unwrap(), [0x7D, 0x01]);
    assert_eq!(asm64.jle_bytes(JumpOffset::Rel8(1)).unwrap(), [0x7E, 0x01]);
    assert_eq!(asm64.jng_bytes(JumpOffset::Rel8(1)).unwrap(), [0x7E, 0x01]);
    assert_eq!(asm64.jnle_bytes(JumpOffset::Rel8(1)).unwrap(), [0x7F, 0x01]);
}

#[test]
fn test_rip_relative_and_jmp_abs() {
    let asm64 = Assembler::x86_64();
    let asm32 = Assembler::x86();

    // Direct RIP-relative jumps
    assert_eq!(
        asm64.jmp_indirect_bytes(Memory::rip_rel(0, OperandSize::Bit64)).unwrap(),
        [0xFF, 0x25, 0x00, 0x00, 0x00, 0x00]
    );
    assert_eq!(
        asm64.jmp_indirect_bytes(Memory::rip_rel(-16, OperandSize::Bit64)).unwrap(),
        [0xFF, 0x25, 0xF0, 0xFF, 0xFF, 0xFF]
    );

    // 14-byte absolute 64-bit jump stub: jmp qword ptr [rip + 0]; dq target
    assert_eq!(
        asm64.jmp_abs_bytes_no_clobber(0x1122_3344_5566_7788).unwrap(),
        [0xFF, 0x25, 0x00, 0x00, 0x00, 0x00, 0x88, 0x77, 0x66, 0x55, 0x44, 0x33, 0x22, 0x11]
    );

    // RIP-relative memory operands work across other instructions too
    assert_eq!(
        asm64.mov_bytes(Reg64::RAX, Memory::rip_rel(0x1234, OperandSize::Bit64)).unwrap(),
        [0x48, 0x8B, 0x05, 0x34, 0x12, 0x00, 0x00]
    );
    assert_eq!(
        asm64.mov_bytes(Reg64::R12, Memory::rip_rel(-4, OperandSize::Bit64)).unwrap(),
        [0x4C, 0x8B, 0x25, 0xFC, 0xFF, 0xFF, 0xFF]
    );
    assert_eq!(
        asm64.cmp_bytes(Memory::rip_rel(8, OperandSize::Bit32), Immediate::Signed(1)).unwrap(),
        [0x81, 0x3D, 0x08, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00]
    );
    assert_eq!(
        asm64.movups_bytes(RegXmm::XMM8, Memory::rip_rel(0x20, OperandSize::Bit128)).unwrap(),
        [0x44, 0x0F, 0x10, 0x05, 0x20, 0x00, 0x00, 0x00]
    );

    // Rejected in 32-bit x86 mode
    assert_eq!(
        asm32.jmp_abs_bytes_no_clobber(0x1234_5678),
        Err(AsmError::UnsupportedInMode {
            arch: Arch::X86,
            operand: Operand::Mem(Memory::rip_rel(0, OperandSize::Bit64)),
        })
    );
    assert_eq!(
        asm32.mov_bytes(Reg32::EAX, Memory::rip_rel(0, OperandSize::Bit32)),
        Err(AsmError::UnsupportedInMode {
            arch: Arch::X86,
            operand: Operand::Mem(Memory::rip_rel(0, OperandSize::Bit32)),
        })
    );
}

#[test]
fn test_jmp_rel() {
    let asm64 = Assembler::x86_64();
    let asm32 = Assembler::x86();

    // Short relative jumps (EB rel8)
    assert_eq!(asm64.jmp_rel_bytes(JumpOffset::Rel8(5)).unwrap(), [0xEB, 0x05]);
    assert_eq!(asm64.jmp_rel_bytes(JumpOffset::Rel8(-2)).unwrap(), [0xEB, 0xFE]);
    assert_eq!(asm32.jmp_rel_bytes(JumpOffset::Rel8(i8::MAX)).unwrap(), [0xEB, 0x7F]);
    assert_eq!(asm32.jmp_rel_bytes(JumpOffset::Rel8(i8::MIN)).unwrap(), [0xEB, 0x80]);

    // Near relative jumps (E9 rel32) — explicit 5-byte form in both X86 and X86_64
    assert_eq!(asm64.jmp_rel_bytes(JumpOffset::Rel32(5)).unwrap(), [0xE9, 0x05, 0x00, 0x00, 0x00]);
    assert_eq!(asm64.jmp_rel_bytes(JumpOffset::Rel32(-5)).unwrap(), [0xE9, 0xFB, 0xFF, 0xFF, 0xFF]);
    assert_eq!(
        asm32.jmp_rel_bytes(JumpOffset::Rel32(0x1234_5678)).unwrap(),
        [0xE9, 0x78, 0x56, 0x34, 0x12]
    );
    assert_eq!(
        asm32.jmp_rel_bytes(JumpOffset::Rel32(i32::MIN)).unwrap(),
        [0xE9, 0x00, 0x00, 0x00, 0x80]
    );
}

#[test]
fn test_call_indirect() {
    let asm64 = Assembler::x86_64();
    let asm32 = Assembler::x86();

    // Indirect reg calls in x86_64
    assert_eq!(asm64.call_indirect_bytes(Reg64::RAX).unwrap(), [0xFF, 0xD0]);
    assert_eq!(asm64.call_indirect_bytes(Reg64::R11).unwrap(), [0x41, 0xFF, 0xD3]);

    // Indirect memory calls in x86_64
    assert_eq!(
        asm64.call_indirect_bytes(Memory::reg(Reg64::RAX, OperandSize::Bit64)).unwrap(),
        [0xFF, 0x10]
    );
    assert_eq!(
        asm64.call_indirect_bytes(Memory::reg(Reg64::R12, OperandSize::Bit64)).unwrap(),
        [0x41, 0xFF, 0x14, 0x24]
    );
    assert_eq!(
        asm64.call_indirect_bytes(Memory::reg(Reg64::RBP, OperandSize::Bit64)).unwrap(),
        [0xFF, 0x55, 0x00]
    );
    assert_eq!(
        asm64.call_indirect_bytes(Memory::addr(0x401000, OperandSize::Bit64)).unwrap(),
        [0xFF, 0x14, 0x25, 0x00, 0x10, 0x40, 0x00]
    );
    assert_eq!(
        asm64.call_indirect_bytes(Memory::reg(Reg32::EAX, OperandSize::Bit64)).unwrap(),
        [0x67, 0xFF, 0x10]
    );
    assert_eq!(
        asm64.call_indirect_bytes(Memory::rip_rel(0, OperandSize::Bit64)).unwrap(),
        [0xFF, 0x15, 0x00, 0x00, 0x00, 0x00]
    );
    assert_eq!(
        asm64.call_indirect_bytes(Memory::rip_rel(-16, OperandSize::Bit64)).unwrap(),
        [0xFF, 0x15, 0xF0, 0xFF, 0xFF, 0xFF]
    );

    // Indirect calls in 32-bit x86
    assert_eq!(asm32.call_indirect_bytes(Reg32::EAX).unwrap(), [0xFF, 0xD0]);
    assert_eq!(asm32.call_indirect_bytes(Reg32::EBX).unwrap(), [0xFF, 0xD3]);
    assert_eq!(
        asm32.call_indirect_bytes(Memory::reg(Reg32::ESP, OperandSize::Bit32)).unwrap(),
        [0xFF, 0x14, 0x24]
    );
    assert_eq!(
        asm32.call_indirect_bytes(Memory::addr(0x401000, OperandSize::Bit32)).unwrap(),
        [0xFF, 0x15, 0x00, 0x10, 0x40, 0x00]
    );

    // Error cases
    assert_eq!(
        asm64.call_indirect_bytes(Reg32::EAX),
        Err(AsmError::UnsupportedInMode { arch: Arch::X86_64, operand: Operand::from(Reg32::EAX) })
    );
    assert_eq!(
        asm64.call_indirect_bytes(Reg16::AX),
        Err(AsmError::UnsupportedOperand { operand: Operand::from(Reg16::AX) })
    );
    assert_eq!(
        asm64.call_indirect_bytes(RegXmm::XMM0),
        Err(AsmError::UnsupportedOperand { operand: Operand::from(RegXmm::XMM0) })
    );
    assert_eq!(
        asm64.call_indirect_bytes(Immediate::Unsigned(0)),
        Err(AsmError::UnsupportedOperand { operand: Operand::Imm(Immediate::Unsigned(0)) })
    );
    assert_eq!(
        asm64.call_indirect_bytes(Memory::reg(Reg64::RAX, OperandSize::Bit32)),
        Err(AsmError::UnsupportedInMode {
            arch: Arch::X86_64,
            operand: Operand::Mem(Memory::reg(Reg64::RAX, OperandSize::Bit32)),
        })
    );
    assert_eq!(
        asm32.call_indirect_bytes(Reg64::RAX),
        Err(AsmError::UnsupportedInMode { arch: Arch::X86, operand: Operand::from(Reg64::RAX) })
    );
    assert_eq!(
        asm32.call_indirect_bytes(Memory::rip_rel(0, OperandSize::Bit32)),
        Err(AsmError::UnsupportedInMode {
            arch: Arch::X86,
            operand: Operand::Mem(Memory::rip_rel(0, OperandSize::Bit32)),
        })
    );
}

#[test]
fn test_call_rel() {
    let asm64 = Assembler::x86_64();
    let asm32 = Assembler::x86();

    // Near relative calls (E8 rel32) in both X86_64 and X86
    assert_eq!(asm64.call_rel_bytes(JumpOffset::Rel32(0)).unwrap(), [0xE8, 0x00, 0x00, 0x00, 0x00]);
    assert_eq!(
        asm64.call_rel_bytes(JumpOffset::Rel32(-5)).unwrap(),
        [0xE8, 0xFB, 0xFF, 0xFF, 0xFF]
    );
    assert_eq!(
        asm32.call_rel_bytes(JumpOffset::Rel32(0x1234_5678)).unwrap(),
        [0xE8, 0x78, 0x56, 0x34, 0x12]
    );
    assert_eq!(
        asm64.call_rel_bytes(JumpOffset::Rel32(i32::MAX)).unwrap(),
        [0xE8, 0xFF, 0xFF, 0xFF, 0x7F]
    );
    assert_eq!(
        asm32.call_rel_bytes(JumpOffset::Rel32(i32::MIN)).unwrap(),
        [0xE8, 0x00, 0x00, 0x00, 0x80]
    );

    // call rel8 does not exist in x86/x86_64
    assert_eq!(
        asm64.call_rel_bytes(JumpOffset::Rel8(5)),
        Err(AsmError::NonExistantInstruction { message: "Call Rel8 doesn't exist in x86".into() })
    );
    assert_eq!(
        asm32.call_rel_bytes(JumpOffset::Rel8(-2)),
        Err(AsmError::NonExistantInstruction { message: "Call Rel8 doesn't exist in x86".into() })
    );
}

#[test]
fn test_lde_assembler_roundtrip() {
    let asm64 = Assembler::x86_64();
    let asm32 = Assembler::x86();

    let x64_samples = vec![
        asm64.nop_bytes().unwrap(),
        asm64.pushf_bytes().unwrap(),
        asm64.popf_bytes().unwrap(),
        asm64.retn_bytes(None).unwrap(),
        asm64.retn_bytes(Some(16)).unwrap(),
        asm64.mov_bytes(Reg64::RAX, Reg64::RBX).unwrap(),
        asm64.mov_bytes(Reg16::AX, Reg16::R12W).unwrap(),
        asm64.mov_bytes(Reg8::SIL, Reg8::R15B).unwrap(),
        asm64.mov_bytes(Reg64::RAX, Immediate::Unsigned(0x1122_3344_5566_7788)).unwrap(),
        asm64.mov_bytes(Reg16::AX, Immediate::Unsigned(0x1234)).unwrap(),
        asm64.mov_bytes(Reg8::AL, Immediate::Unsigned(0x7F)).unwrap(),
        asm64.mov_bytes(Memory::reg(Reg64::R12, OperandSize::Bit64), Reg64::RAX).unwrap(),
        asm64.mov_bytes(Reg64::RBP, Memory::reg(Reg64::RBP, OperandSize::Bit64)).unwrap(),
        asm64
            .mov_bytes(Memory::addr(0x401000, OperandSize::Bit32), Immediate::Unsigned(1))
            .unwrap(),
        asm64.mov_bytes(Reg64::RAX, Memory::rip_rel(-16, OperandSize::Bit64)).unwrap(),
        asm64.mov_bytes(Reg64::RAX, Memory::reg(Reg32::EAX, OperandSize::Bit64)).unwrap(),
        asm64.add_bytes(Reg64::RSP, Immediate::Signed(-32)).unwrap(),
        asm64
            .sub_bytes(Memory::reg(Reg64::RBX, OperandSize::Bit16), Immediate::Unsigned(4))
            .unwrap(),
        asm64.test_bytes(Reg8::DIL, Immediate::Unsigned(1)).unwrap(),
        asm64.cmp_bytes(Memory::rip_rel(8, OperandSize::Bit32), Immediate::Signed(1)).unwrap(),
        asm64.push_bytes(Reg64::R15).unwrap(),
        asm64.pop_bytes(Reg16::AX).unwrap(),
        asm64.push_bytes(Immediate::Signed(-1)).unwrap(),
        asm64.push_bytes(Immediate::Unsigned(0x123456)).unwrap(),
        asm64.jmp_indirect_bytes(Reg64::R11).unwrap(),
        asm64.call_indirect_bytes(Memory::rip_rel(0, OperandSize::Bit64)).unwrap(),
        asm64.jmp_rel_bytes(JumpOffset::Rel8(-2)).unwrap(),
        asm64.jmp_rel_bytes(JumpOffset::Rel32(0x1234)).unwrap(),
        asm64.call_rel_bytes(JumpOffset::Rel32(-5)).unwrap(),
        asm64.je_bytes(JumpOffset::Rel8(3)).unwrap(),
        asm64.jne_bytes(JumpOffset::Rel32(-14)).unwrap(),
        asm64.movups_bytes(RegXmm::XMM8, Memory::reg(Reg32::EBP, OperandSize::Bit128)).unwrap(),
        asm64.movups_bytes(RegXmm::XMM0, RegXmm::XMM15).unwrap(),
    ];

    for instr in &x64_samples {
        assert_eq!(find_op_boundary(Arch::X86_64, instr, 0), Ok(instr.len()), "{instr:02X?}");
    }

    // Walk a multi-instruction stream using start_pos
    let mut stream = Vec::new();
    for instr in &x64_samples {
        stream.extend_from_slice(instr);
    }
    let mut pos = 0;
    for instr in &x64_samples {
        let len = find_op_boundary(Arch::X86_64, &stream, pos).unwrap();
        assert_eq!(len, instr.len());
        pos += len;
    }
    assert_eq!(pos, stream.len());

    let x86_samples = [
        asm32.mov_bytes(Reg32::EAX, Immediate::Unsigned(0x1234_5678)).unwrap(),
        asm32.mov_bytes(Reg16::AX, Immediate::Unsigned(0x1234)).unwrap(),
        asm32.add_bytes(Memory::reg(Reg32::ESP, OperandSize::Bit32), Reg32::EAX).unwrap(),
        asm32.cmp_bytes(Memory::addr(0x401000, OperandSize::Bit32), Immediate::Signed(1)).unwrap(),
        asm32.call_indirect_bytes(Memory::addr(0x401000, OperandSize::Bit32)).unwrap(),
        asm32.jg_bytes(JumpOffset::Rel32(-10)).unwrap(),
        asm32.movups_bytes(RegXmm::XMM0, Memory::reg(Reg32::EBP, OperandSize::Bit128)).unwrap(),
    ];

    for instr in &x86_samples {
        assert_eq!(find_op_boundary(Arch::X86, instr, 0), Ok(instr.len()), "{instr:02X?}");
    }
}

#[test]
fn test_lde_special_cases_and_errors() {
    // Group 3 (0xF6 / 0xF7): reg <= 1 (TEST) has immediate, reg >= 2 (NOT/NEG/MUL/DIV) does not
    assert_eq!(find_op_boundary(Arch::X86_64, &[0xF6, 0xC0, 0x01], 0), Ok(3)); // test al, 1
    assert_eq!(find_op_boundary(Arch::X86_64, &[0xF6, 0xD0], 0), Ok(2)); // not al
    assert_eq!(
        find_op_boundary(Arch::X86_64, &[0x48, 0xF7, 0x00, 0x78, 0x56, 0x34, 0x12], 0),
        Ok(7)
    ); // test qword [rax], 0x12345678
    assert_eq!(find_op_boundary(Arch::X86_64, &[0x48, 0xF7, 0xD8], 0), Ok(3)); // neg rax

    // REX.W wins over 0x66 for 0xB8..=0xBF (8-byte immediate)
    assert_eq!(
        find_op_boundary(Arch::X86_64, &[0x66, 0x48, 0xB8, 1, 2, 3, 4, 5, 6, 7, 8], 0),
        Ok(11)
    );

    // Moffs (0xA0..=0xA3)
    assert_eq!(find_op_boundary(Arch::X86_64, &[0xA1, 1, 2, 3, 4, 5, 6, 7, 8], 0), Ok(9));
    assert_eq!(find_op_boundary(Arch::X86_64, &[0x67, 0xA1, 1, 2, 3, 4], 0), Ok(6));
    assert_eq!(find_op_boundary(Arch::X86, &[0xA1, 1, 2, 3, 4], 0), Ok(5));
    assert_eq!(find_op_boundary(Arch::X86, &[0x67, 0xA1, 1, 2], 0), Ok(4));

    // Mode differences: 0x40 is INC EAX in X86 vs REX in X86_64; 0x9A is CALLF in X86
    assert_eq!(find_op_boundary(Arch::X86, &[0x40], 0), Ok(1));
    assert_eq!(find_op_boundary(Arch::X86, &[0x9A, 1, 2, 3, 4, 5, 6], 0), Ok(7));
    assert_eq!(find_op_boundary(Arch::X86, &[0x66, 0x9A, 1, 2, 3, 4], 0), Ok(6));
    assert_eq!(
        find_op_boundary(Arch::X86_64, &[0x9A, 1, 2, 3, 4, 5, 6], 0),
        Err(LdeError::FailedToFindLength)
    );

    // 2-byte (0F 1F multi-byte NOP, SYSCALL, BSWAP) and 3-byte (0F 38 / 0F 3A) opcodes
    assert_eq!(find_op_boundary(Arch::X86_64, &[0x0F, 0x1F, 0x44, 0x00, 0x00], 0), Ok(5));
    assert_eq!(find_op_boundary(Arch::X86_64, &[0x0F, 0x05], 0), Ok(2));
    assert_eq!(find_op_boundary(Arch::X86_64, &[0x48, 0x0F, 0xC8], 0), Ok(3));
    assert_eq!(find_op_boundary(Arch::X86_64, &[0x66, 0x0F, 0x38, 0x00, 0xC1], 0), Ok(5)); // pshufb
    assert_eq!(find_op_boundary(Arch::X86_64, &[0x66, 0x0F, 0x3A, 0x0F, 0xC1, 0x04], 0), Ok(6)); // palignr

    // ENTER (0xC8) and SIB + disp32 ([disp32] / [r12 + disp8])
    assert_eq!(find_op_boundary(Arch::X86_64, &[0xC8, 0x10, 0x00, 0x00], 0), Ok(4));
    assert_eq!(find_op_boundary(Arch::X86_64, &[0x49, 0x89, 0x44, 0x24, 0x08], 0), Ok(5)); // mov [r12+8], rax

    // Error cases: out of bounds, invalid in mode, >15 bytes
    assert_eq!(
        find_op_boundary(Arch::X86_64, &[0x66], 0),
        Err(LdeError::OutOfBounds { position: 1, buffer_size: 1 })
    );
    assert_eq!(
        find_op_boundary(Arch::X86_64, &[0x48, 0x89], 0),
        Err(LdeError::OutOfBounds { position: 2, buffer_size: 2 })
    );
    assert_eq!(find_op_boundary(Arch::X86_64, &[0x06], 0), Err(LdeError::FailedToFindLength));
    assert_eq!(find_op_boundary(Arch::X86_64, &[0x66; 16], 0), Err(LdeError::FailedToFindLength));
}

#[test]
fn test_memory_sib_index_base() {
    let asm64 = Assembler::x86_64();
    let asm32 = Assembler::x86();

    // [rax + rbx*4]
    let mem = Memory::sib(
        SibScale::Scale4,
        Some(Reg64::RBX.into()),
        Some(Reg64::RAX.into()),
        None,
        OperandSize::Bit64,
    );
    assert_eq!(asm64.mov_bytes(Reg64::RAX, mem).unwrap(), [0x48, 0x8B, 0x04, 0x98]);

    // [rsp + rbx*4] (RSP as base is valid!)
    let mem = Memory::sib(
        SibScale::Scale4,
        Some(Reg64::RBX.into()),
        Some(Reg64::RSP.into()),
        None,
        OperandSize::Bit64,
    );
    assert_eq!(asm64.mov_bytes(Reg64::RAX, mem).unwrap(), [0x48, 0x8B, 0x04, 0x9C]);

    // [rbp + rbx*4] and [rbp + rbx*4 + 4] (must force disp8 +0 for None, and 1-byte disp8 for 4)
    let mem = Memory::sib(
        SibScale::Scale4,
        Some(Reg64::RBX.into()),
        Some(Reg64::RBP.into()),
        None,
        OperandSize::Bit64,
    );
    assert_eq!(asm64.mov_bytes(Reg64::RAX, mem).unwrap(), [0x48, 0x8B, 0x44, 0x9D, 0x00]);
    let mem = Memory::sib(
        SibScale::Scale4,
        Some(Reg64::RBX.into()),
        Some(Reg64::RBP.into()),
        Some(4),
        OperandSize::Bit64,
    );
    assert_eq!(asm64.mov_bytes(Reg64::RAX, mem).unwrap(), [0x48, 0x8B, 0x44, 0x9D, 0x04]);

    // Extended registers: [r13 + r12*8 + 0x10] (REX.W=1, REX.X=1, REX.B=1 -> 0x4B; R12 valid as index!)
    let mem = Memory::sib(
        SibScale::Scale8,
        Some(Reg64::R12.into()),
        Some(Reg64::R13.into()),
        Some(0x10),
        OperandSize::Bit64,
    );
    assert_eq!(asm64.mov_bytes(Reg64::RAX, mem).unwrap(), [0x4B, 0x8B, 0x44, 0xE5, 0x10]);

    // [r13 + r12*8] (R13 as base with disp=None also forces disp8 +0)
    let mem = Memory::sib(
        SibScale::Scale8,
        Some(Reg64::R12.into()),
        Some(Reg64::R13.into()),
        None,
        OperandSize::Bit64,
    );
    assert_eq!(asm64.mov_bytes(Reg64::RAX, mem).unwrap(), [0x4B, 0x8B, 0x44, 0xE5, 0x00]);

    // disp8 boundary values: -128 and 127 fit in disp8; -129 and 128 need disp32
    let mem = Memory::sib(
        SibScale::Scale2,
        Some(Reg64::RBX.into()),
        Some(Reg64::RAX.into()),
        Some(-128),
        OperandSize::Bit64,
    );
    assert_eq!(asm64.mov_bytes(Reg64::RAX, mem).unwrap(), [0x48, 0x8B, 0x44, 0x58, 0x80]);
    let mem = Memory::sib(
        SibScale::Scale2,
        Some(Reg64::RBX.into()),
        Some(Reg64::RAX.into()),
        Some(127),
        OperandSize::Bit64,
    );
    assert_eq!(asm64.mov_bytes(Reg64::RAX, mem).unwrap(), [0x48, 0x8B, 0x44, 0x58, 0x7F]);
    let mem = Memory::sib(
        SibScale::Scale2,
        Some(Reg64::RBX.into()),
        Some(Reg64::RAX.into()),
        Some(128),
        OperandSize::Bit64,
    );
    assert_eq!(
        asm64.mov_bytes(Reg64::RAX, mem).unwrap(),
        [0x48, 0x8B, 0x84, 0x58, 0x80, 0x00, 0x00, 0x00]
    );

    // No base: [rax*4 + 4] and [rax*4] MUST emit 4-byte disp32 (mod=00, sib_base=5)
    let mem = Memory::sib(
        SibScale::Scale4,
        Some(Reg64::RAX.into()),
        None,
        Some(4),
        OperandSize::Bit64,
    );
    assert_eq!(
        asm64.mov_bytes(Reg64::RAX, mem).unwrap(),
        [0x48, 0x8B, 0x04, 0x85, 0x04, 0x00, 0x00, 0x00]
    );
    let mem = Memory::sib(
        SibScale::Scale4,
        Some(Reg64::RAX.into()),
        None,
        None,
        OperandSize::Bit64,
    );
    assert_eq!(
        asm64.mov_bytes(Reg64::RAX, mem).unwrap(),
        [0x48, 0x8B, 0x04, 0x85, 0x00, 0x00, 0x00, 0x00]
    );

    // 32-bit base/index in X86_64 uses 0x67 address-size prefix
    let mem = Memory::sib(
        SibScale::Scale4,
        Some(Reg32::ECX.into()),
        Some(Reg32::EAX.into()),
        Some(0x1234_5678),
        OperandSize::Bit64,
    );
    assert_eq!(
        asm64.mov_bytes(Reg64::RAX, mem).unwrap(),
        [0x67, 0x48, 0x8B, 0x84, 0x88, 0x78, 0x56, 0x34, 0x12]
    );

    // 32-bit x86 mode SIB: [ebp + ecx*2] and [eax*4 + 8]
    let mem = Memory::sib(
        SibScale::Scale2,
        Some(Reg32::ECX.into()),
        Some(Reg32::EBP.into()),
        None,
        OperandSize::Bit32,
    );
    assert_eq!(asm32.mov_bytes(Reg32::EAX, mem).unwrap(), [0x8B, 0x44, 0x4D, 0x00]);
    let mem = Memory::sib(
        SibScale::Scale4,
        Some(Reg32::EAX.into()),
        None,
        Some(8),
        OperandSize::Bit32,
    );
    assert_eq!(asm32.mov_bytes(Reg32::EAX, mem).unwrap(), [0x8B, 0x04, 0x85, 0x08, 0x00, 0x00, 0x00]);

    // LDE agrees on SIB lengths too
    let sib_bytes = asm64
        .mov_bytes(
            Reg64::R8,
            Memory::sib(
                SibScale::Scale8,
                Some(Reg64::R12.into()),
                Some(Reg64::R13.into()),
                Some(-128),
                OperandSize::Bit64,
            ),
        )
        .unwrap();
    assert_eq!(find_op_boundary(Arch::X86_64, &sib_bytes, 0), Ok(sib_bytes.len()));

    // Error cases: RSP/ESP as index, mixed 64/32 base+index, R8+ in 32-bit mode
    let bad_rsp_index = Memory::sib(
        SibScale::Scale2,
        Some(Reg64::RSP.into()),
        Some(Reg64::RAX.into()),
        None,
        OperandSize::Bit64,
    );
    assert_eq!(
        asm64.mov_bytes(Reg64::RAX, bad_rsp_index),
        Err(AsmError::UnsupportedOperand { operand: Operand::Mem(bad_rsp_index) })
    );
    let bad_mixed = Memory::sib(
        SibScale::Scale2,
        Some(Reg32::EBX.into()),
        Some(Reg64::RAX.into()),
        None,
        OperandSize::Bit64,
    );
    assert_eq!(
        asm64.mov_bytes(Reg64::RAX, bad_mixed),
        Err(AsmError::UnsupportedOperand { operand: Operand::Mem(bad_mixed) })
    );
    let bad_x86_r8 = Memory::sib(
        SibScale::Scale2,
        Some(Reg64::R8.into()),
        Some(Reg32::EAX.into()),
        None,
        OperandSize::Bit32,
    );
    assert_eq!(
        asm32.mov_bytes(Reg32::EAX, bad_x86_r8),
        Err(AsmError::UnsupportedInMode { arch: Arch::X86, operand: Operand::Mem(bad_x86_r8) })
    );
}
