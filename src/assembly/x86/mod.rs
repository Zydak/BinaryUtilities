pub struct Assembler {}

#[derive(Clone, Copy)]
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
pub enum OperandSize {
    Bit8,
    Bit16,
    Bit32,
    Bit64,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Register {
    id: u8,
    size: OperandSize,
}

impl From<Reg64> for Register {
    fn from(reg: Reg64) -> Self {
        return Self {
            id: reg as u8,
            size: OperandSize::Bit64,
        };
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Immediate {
    value: u64,
}

impl From<u64> for Immediate {
    fn from(value: u64) -> Self {
        Self { value }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Operand {
    Reg(Register),
    Imm(Immediate),
}

impl From<Register> for Operand {
    fn from(reg: Register) -> Self {
        return Operand::Reg(reg);
    }
}

impl From<Reg64> for Operand {
    fn from(reg: Reg64) -> Self {
        Operand::Reg(reg.into())
    }
}

impl From<Immediate> for Operand {
    fn from(imm: Immediate) -> Self {
        Operand::Imm(imm)
    }
}

impl From<u64> for Operand {
    fn from(value: u64) -> Self {
        Operand::Imm(value.into())
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum AsmError {
    SizeMismatch { dst: OperandSize, src: OperandSize },
    ImmediateOutOfRange { size: OperandSize, value: u64 },
    UnsupportedOperands { dst: Operand, src: Operand },
}

impl Assembler {
    fn create_rex_byte(w: bool, r: bool, x: bool, b: bool) -> u8 {
        return 0b01000000 | ((w as u8) << 3) | ((r as u8) << 2) | ((x as u8) << 1) | (b as u8);
    }

    fn create_modrm_byte(m: u8, r: u8, rm: u8) -> u8 {
        return ((m & 0b11) << 6) | ((r & 0b111) << 3) | (rm & 0b111);
    }

    fn encode_reg_reg(opcode: u8, dst: Register, src: Register) -> Result<Vec<u8>, AsmError> {
        let mut output = Vec::new();
        if dst.size != src.size {
            return Err(AsmError::SizeMismatch {
                dst: dst.size,
                src: src.size,
            });
        }

        if dst.size == OperandSize::Bit16 {
            output.push(0x66); // 16 bit prefix
        }

        let w = dst.size == OperandSize::Bit64;
        let r = (src.id & 0b1000) != 0;
        let x = false;
        let b = (dst.id & 0b1000) != 0;
        if w || r || b {
            output.push(Assembler::create_rex_byte(w, r, x, b));
        }
        output.push(opcode);
        output.push(Assembler::create_modrm_byte(0b11, src.id, dst.id));

        return Ok(output);
    }

    fn encode_mov_reg_imm(dst: Register, imm: Immediate) -> Result<Vec<u8>, AsmError> {
        let mut output = Vec::new();

        if dst.size == OperandSize::Bit16 {
            output.push(0x66);
        }

        let w = dst.size == OperandSize::Bit64;
        let b = (dst.id & 0b1000) != 0;
        if w || b {
            output.push(Assembler::create_rex_byte(w, false, false, b));
        }

        let base_opcode = if dst.size == OperandSize::Bit8 {
            0xB0
        } else {
            0xB8
        };
        output.push(base_opcode + (dst.id & 0b111));

        match dst.size {
            OperandSize::Bit8 => {
                if imm.value > u8::MAX as u64 {
                    return Err(AsmError::ImmediateOutOfRange {
                        size: dst.size,
                        value: imm.value,
                    });
                }
                output.push(imm.value as u8);
            }
            OperandSize::Bit16 => {
                if imm.value > u16::MAX as u64 {
                    return Err(AsmError::ImmediateOutOfRange {
                        size: dst.size,
                        value: imm.value,
                    });
                }
                output.extend_from_slice(&(imm.value as u16).to_le_bytes());
            }
            OperandSize::Bit32 => {
                if imm.value > u32::MAX as u64 {
                    return Err(AsmError::ImmediateOutOfRange {
                        size: dst.size,
                        value: imm.value,
                    });
                }
                output.extend_from_slice(&(imm.value as u32).to_le_bytes());
            }
            OperandSize::Bit64 => {
                output.extend_from_slice(&imm.value.to_le_bytes());
            }
        }

        Ok(output)
    }

    pub fn mov_bytes(
        dst: impl Into<Operand>,
        src: impl Into<Operand>,
    ) -> Result<Vec<u8>, AsmError> {
        let dst = dst.into();
        let src = src.into();

        let output = match (dst, src) {
            (Operand::Reg(dst_reg), Operand::Reg(src_reg)) => {
                let opcode = if dst_reg.size == OperandSize::Bit8 {
                    0x88
                } else {
                    0x89
                };

                Assembler::encode_reg_reg(opcode, dst_reg, src_reg)?
            }
            (Operand::Reg(dst_reg), Operand::Imm(imm)) => {
                Assembler::encode_mov_reg_imm(dst_reg, imm)?
            }
            (op1, op2) => {
                return Err(AsmError::UnsupportedOperands { dst: op1, src: op2 });
            }
        };

        return Ok(output);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_mov() {
            assert_eq!(
                Assembler::mov_bytes(Reg64::RAX, Reg64::RBX).unwrap(),
                [0x48, 0x89, 0xD8]
            );
        }

        #[test]
        fn test_mov_imm() {
            assert_eq!(
                Assembler::mov_bytes(Reg64::RAX, 0x111).unwrap(),
                [0x48, 0xB8, 0x11, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]
            );
            assert_eq!(
                Assembler::mov_bytes(Reg64::R12, 0x1122334455667788).unwrap(),
                [0x49, 0xBC, 0x88, 0x77, 0x66, 0x55, 0x44, 0x33, 0x22, 0x11]
            );
            assert_eq!(
                Assembler::mov_bytes(
                    Register {
                        id: 0,
                        size: OperandSize::Bit32
                    },
                    0x12345678
                )
                .unwrap(),
                [0xB8, 0x78, 0x56, 0x34, 0x12]
            );
            assert_eq!(
                Assembler::mov_bytes(
                    Register {
                        id: 0,
                        size: OperandSize::Bit8
                    },
                    0x100
                ),
                Err(AsmError::ImmediateOutOfRange {
                    size: OperandSize::Bit8,
                    value: 0x100
                })
            );
        }
    }
}
