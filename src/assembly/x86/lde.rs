use super::Arch;

struct Cursor<'a> {
    bytes: &'a [u8],
    pos: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub enum LdeError {
    OutOfBounds { position: usize, buffer_size: usize },
    FailedToFindLength,
}

impl<'a> Cursor<'a> {
    fn new(bytes: &'a [u8], pos: usize) -> Self {
        return Cursor { bytes, pos };
    }

    fn get_current_u8(&self) -> Result<u8, LdeError> {
        return self
            .bytes
            .get(self.pos)
            .copied()
            .ok_or(LdeError::OutOfBounds { position: self.pos, buffer_size: self.bytes.len() });
    }

    fn get_current_u8_and_move(&mut self) -> Result<u8, LdeError> {
        let byte = self.get_current_u8()?;
        self.pos += 1;
        return Ok(byte);
    }

    fn skip(&mut self, n: usize) -> Result<(), LdeError> {
        if self.pos + n > self.bytes.len() {
            return Err(LdeError::OutOfBounds {
                position: self.pos + n,
                buffer_size: self.bytes.len(),
            });
        }
        self.pos += n;
        return Ok(());
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ImmKind {
    None,
    Imm8,
    Imm16,
    ImmZ,       // 2 bytes if operand_size_override (0x66), else 4
    ImmV,       // 8 if rex_w, else 2 if 0x66, else 4 (0xB8..=0xBF)
    Moffs,      // 8 in x64 (4 if 0x67), 4 in x86 (2 if 0x67) — 0xA0..=0xA3
    FarPtr,     // 4 if 0x66, else 6 (32bit 0x9A / 0xEA)
    Enter,      // 3 bytes (imm16 + imm8) — 0xC8
    Group3Imm8, // 0xF6: Imm8 if ModRM.reg <= 1 (TEST), else None
    Group3ImmZ, // 0xF7: ImmZ if ModRM.reg <= 1 (TEST), else None
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct OpcodeSpec {
    has_modrm: bool,
    imm: ImmKind,
}

const fn modrm(imm: ImmKind) -> Option<OpcodeSpec> {
    Some(OpcodeSpec { has_modrm: true, imm })
}

const fn plain(imm: ImmKind) -> Option<OpcodeSpec> {
    Some(OpcodeSpec { has_modrm: false, imm })
}

// From Intel SDM Vol. 2 Appendix A (Table A-2)
const fn build_one_byte_table(is_64bit: bool) -> [Option<OpcodeSpec>; 256] {
    let mut t = [None; 256];

    // 0x00..=0x3F: 8 ALU blocks (ADD, OR, ADC, SBB, AND, SUB, XOR, CMP)
    let mut row = 0usize;
    while row < 8 {
        let base = row * 8;
        t[base] = modrm(ImmKind::None);
        t[base + 1] = modrm(ImmKind::None);
        t[base + 2] = modrm(ImmKind::None);
        t[base + 3] = modrm(ImmKind::None);
        t[base + 4] = plain(ImmKind::Imm8);
        t[base + 5] = plain(ImmKind::ImmZ);
        if !is_64bit {
            t[base + 6] = plain(ImmKind::None);
            t[base + 7] = plain(ImmKind::None);
        }
        row += 1;
    }

    // 0x0F is the 2 byte escape; 0x26/0x2E/0x36/0x3E are segment prefixes.
    t[0x0F] = None;
    t[0x26] = None;
    t[0x2E] = None;
    t[0x36] = None;
    t[0x3E] = None;

    // 0x40..=0x4F: INC/DEC in 32bit mode (REX prefix in 64bit mode)
    if !is_64bit {
        let mut op = 0x40;
        while op <= 0x4F {
            t[op] = plain(ImmKind::None);
            op += 1;
        }
    }

    // 0x50..=0x5F: PUSH/POP reg
    let mut op = 0x50;
    while op <= 0x5F {
        t[op] = plain(ImmKind::None);
        op += 1;
    }

    // 0x60..=0x6F
    if !is_64bit {
        t[0x60] = plain(ImmKind::None); // PUSHA/PUSHAD
        t[0x61] = plain(ImmKind::None); // POPA/POPAD
        t[0x62] = modrm(ImmKind::None); // BOUND
    }
    t[0x63] = modrm(ImmKind::None); // ARPL (x86) / MOVSXD (x64)
    // 0x64..=0x67 are prefixes
    t[0x68] = plain(ImmKind::ImmZ); // PUSH imm16/32
    t[0x69] = modrm(ImmKind::ImmZ); // IMUL r, r/m, imm16/32
    t[0x6A] = plain(ImmKind::Imm8); // PUSH imm8
    t[0x6B] = modrm(ImmKind::Imm8); // IMUL r, r/m, imm8
    t[0x6C] = plain(ImmKind::None); // INSB
    t[0x6D] = plain(ImmKind::None); // INSW/INSD
    t[0x6E] = plain(ImmKind::None); // OUTSB
    t[0x6F] = plain(ImmKind::None); // OUTSW/OUTSD

    // 0x70..=0x7F: Jcc rel8
    let mut op = 0x70;
    while op <= 0x7F {
        t[op] = plain(ImmKind::Imm8);
        op += 1;
    }

    // 0x80..=0x8F
    t[0x80] = modrm(ImmKind::Imm8);
    t[0x81] = modrm(ImmKind::ImmZ);
    if !is_64bit {
        t[0x82] = modrm(ImmKind::Imm8);
    }
    t[0x83] = modrm(ImmKind::Imm8);
    let mut op = 0x84;
    while op <= 0x8F {
        t[op] = modrm(ImmKind::None); // TEST, XCHG, MOV, LEA, POP r/m
        op += 1;
    }

    // 0x90..=0x9F
    let mut op = 0x90;
    while op <= 0x9F {
        t[op] = plain(ImmKind::None);
        op += 1;
    }
    t[0x9A] = if is_64bit { None } else { plain(ImmKind::FarPtr) }; // CALLF ptr16:16/32

    // 0xA0..=0xAF
    t[0xA0] = plain(ImmKind::Moffs);
    t[0xA1] = plain(ImmKind::Moffs);
    t[0xA2] = plain(ImmKind::Moffs);
    t[0xA3] = plain(ImmKind::Moffs);
    t[0xA4] = plain(ImmKind::None);
    t[0xA5] = plain(ImmKind::None);
    t[0xA6] = plain(ImmKind::None);
    t[0xA7] = plain(ImmKind::None);
    t[0xA8] = plain(ImmKind::Imm8); // TEST AL, imm8
    t[0xA9] = plain(ImmKind::ImmZ); // TEST EAX/RAX, imm32
    let mut op = 0xAA;
    while op <= 0xAF {
        t[op] = plain(ImmKind::None);
        op += 1;
    }

    // 0xB0..=0xBF: MOV r, imm
    let mut op = 0xB0;
    while op <= 0xB7 {
        t[op] = plain(ImmKind::Imm8);
        op += 1;
    }
    let mut op = 0xB8;
    while op <= 0xBF {
        t[op] = plain(ImmKind::ImmV);
        op += 1;
    }

    // 0xC0..=0xCF
    t[0xC0] = modrm(ImmKind::Imm8);
    t[0xC1] = modrm(ImmKind::Imm8);
    t[0xC2] = plain(ImmKind::Imm16); // RET imm16
    t[0xC3] = plain(ImmKind::None); // RET
    if !is_64bit {
        t[0xC4] = modrm(ImmKind::None); // LES
        t[0xC5] = modrm(ImmKind::None); // LDS
    }
    t[0xC6] = modrm(ImmKind::Imm8); // MOV r/m8, imm8
    t[0xC7] = modrm(ImmKind::ImmZ); // MOV r/m, imm16/32
    t[0xC8] = plain(ImmKind::Enter); // ENTER imm16, imm8
    t[0xC9] = plain(ImmKind::None); // LEAVE
    t[0xCA] = plain(ImmKind::Imm16); // RETF imm16
    t[0xCB] = plain(ImmKind::None); // RETF
    t[0xCC] = plain(ImmKind::None); // INT3
    t[0xCD] = plain(ImmKind::Imm8); // INT imm8
    if !is_64bit {
        t[0xCE] = plain(ImmKind::None); // INTO
    }
    t[0xCF] = plain(ImmKind::None); // IRET

    // 0xD0..=0xDF
    t[0xD0] = modrm(ImmKind::None);
    t[0xD1] = modrm(ImmKind::None);
    t[0xD2] = modrm(ImmKind::None);
    t[0xD3] = modrm(ImmKind::None);
    if !is_64bit {
        t[0xD4] = plain(ImmKind::Imm8); // AAM
        t[0xD5] = plain(ImmKind::Imm8); // AAD
        t[0xD6] = plain(ImmKind::None); // SALC
    }
    t[0xD7] = plain(ImmKind::None); // XLATB
    let mut op = 0xD8;
    while op <= 0xDF {
        t[op] = modrm(ImmKind::None); // x87 FPU
        op += 1;
    }

    // 0xE0..=0xEF
    let mut op = 0xE0;
    while op <= 0xE7 {
        t[op] = plain(ImmKind::Imm8); // LOOP*/JCXZ/IN/OUT imm8
        op += 1;
    }
    t[0xE8] = plain(ImmKind::ImmZ); // CALL rel32
    t[0xE9] = plain(ImmKind::ImmZ); // JMP rel32
    if !is_64bit {
        t[0xEA] = plain(ImmKind::FarPtr); // JMPF ptr16:16/32
    }
    t[0xEB] = plain(ImmKind::Imm8); // JMP rel8
    let mut op = 0xEC;
    while op <= 0xEF {
        t[op] = plain(ImmKind::None); // IN/OUT DX
        op += 1;
    }

    // 0xF0..=0xFF (0xF0/0xF2/0xF3 are prefixes)
    t[0xF1] = plain(ImmKind::None); // INT1
    t[0xF4] = plain(ImmKind::None); // HLT
    t[0xF5] = plain(ImmKind::None); // CMC
    t[0xF6] = modrm(ImmKind::Group3Imm8);
    t[0xF7] = modrm(ImmKind::Group3ImmZ);
    t[0xF8] = plain(ImmKind::None);
    t[0xF9] = plain(ImmKind::None);
    t[0xFA] = plain(ImmKind::None);
    t[0xFB] = plain(ImmKind::None);
    t[0xFC] = plain(ImmKind::None);
    t[0xFD] = plain(ImmKind::None);
    t[0xFE] = modrm(ImmKind::None);
    t[0xFF] = modrm(ImmKind::None);

    t
}

// From Intel SDM Vol. 2 Appendix A (Table A-3: Two byte 0F Map)
const fn build_two_byte_table() -> [Option<OpcodeSpec>; 256] {
    // Most 2 byte 0F xx opcodes take ModR/M with no immediate.
    let mut t = [modrm(ImmKind::None); 256];

    // Unassigned / prefix-escaped / invalid slots
    t[0x04] = None;
    t[0x0A] = None;
    t[0x0C] = None;
    t[0x36] = None;
    t[0x38] = None; // 3 byte escape 0F 38
    t[0x39] = None;
    t[0x3A] = None; // 3 byte escape 0F 3A
    let mut op = 0x3B;
    while op <= 0x3F {
        t[op] = None;
        op += 1;
    }

    // No ModR/M, no immediate
    t[0x05] = plain(ImmKind::None); // SYSCALL
    t[0x06] = plain(ImmKind::None); // CLTS
    t[0x07] = plain(ImmKind::None); // SYSRET
    t[0x08] = plain(ImmKind::None); // INVD
    t[0x09] = plain(ImmKind::None); // WBINVD
    t[0x0B] = plain(ImmKind::None); // UD2
    t[0x0E] = plain(ImmKind::None); // FEMMS
    t[0x0F] = modrm(ImmKind::Imm8); // 3DNow!

    let mut op = 0x30;
    while op <= 0x35 {
        t[op] = plain(ImmKind::None); // WRMSR, RDTSC, RDMSR, RDPMC, SYSENTER, SYSEXIT
        op += 1;
    }
    t[0x37] = plain(ImmKind::None); // GETSEC
    t[0x77] = plain(ImmKind::None); // EMMS
    t[0xA0] = plain(ImmKind::None); // PUSH FS
    t[0xA1] = plain(ImmKind::None); // POP FS
    t[0xA2] = plain(ImmKind::None); // CPUID
    t[0xA8] = plain(ImmKind::None); // PUSH GS
    t[0xA9] = plain(ImmKind::None); // POP GS
    t[0xAA] = plain(ImmKind::None); // RSM

    let mut op = 0xC8;
    while op <= 0xCF {
        t[op] = plain(ImmKind::None); // BSWAP
        op += 1;
    }

    // 0F 80..=0F 8F: Jcc rel32 (no ModR/M, ImmZ)
    let mut op = 0x80;
    while op <= 0x8F {
        t[op] = plain(ImmKind::ImmZ);
        op += 1;
    }

    // ModR/M + Imm8
    t[0x70] = modrm(ImmKind::Imm8); // PSHUF*
    t[0x71] = modrm(ImmKind::Imm8); // PSRLW/PSRAW/PSLLW
    t[0x72] = modrm(ImmKind::Imm8); // PSRLD/PSRAD/PSLLD
    t[0x73] = modrm(ImmKind::Imm8); // PSRLQ/PSRLDQ/PSLLQ/PSLLDQ
    t[0xA4] = modrm(ImmKind::Imm8); // SHLD imm8
    t[0xAC] = modrm(ImmKind::Imm8); // SHRD imm8
    t[0xBA] = modrm(ImmKind::Imm8); // BT/BTS/BTR/BTC imm8
    t[0xC2] = modrm(ImmKind::Imm8); // CMPPS/CMPSS/CMPPD/CMPSD
    t[0xC4] = modrm(ImmKind::Imm8); // PINSRW
    t[0xC5] = modrm(ImmKind::Imm8); // PEXTRW
    t[0xC6] = modrm(ImmKind::Imm8); // SHUFPS/SHUFPD

    t
}

const ONE_BYTE_TABLE_X86: [Option<OpcodeSpec>; 256] = build_one_byte_table(false);
const ONE_BYTE_TABLE_X64: [Option<OpcodeSpec>; 256] = build_one_byte_table(true);
const TWO_BYTE_TABLE: [Option<OpcodeSpec>; 256] = build_two_byte_table();

fn lookup_one_byte_spec(arch: Arch, op1: u8) -> Option<OpcodeSpec> {
    match arch {
        Arch::X86 => ONE_BYTE_TABLE_X86[op1 as usize],
        Arch::X86_64 => ONE_BYTE_TABLE_X64[op1 as usize],
    }
}

fn lookup_two_byte_spec(op2: u8) -> Option<OpcodeSpec> {
    TWO_BYTE_TABLE[op2 as usize]
}

// 0F 38 xx: all 3 byte instructions in this map take ModR/M with no immediate (SDM Table A-4).
fn lookup_three_byte_38_spec(_op3: u8) -> Option<OpcodeSpec> {
    modrm(ImmKind::None)
}

// 0F 3A xx: all 3 byte instructions in this map take ModR/M + Imm8 (SDM Table A-5).
fn lookup_three_byte_3a_spec(_op3: u8) -> Option<OpcodeSpec> {
    modrm(ImmKind::Imm8)
}

#[derive(Default)]
struct CurrentOpInfo {
    operand_size_override: bool,
    address_size_override: bool,
    rex_w: bool,
}

// Returns the length in bytes of the single x86/x86-64 instruction starting at start_pos.
pub fn find_ops_boundaries(arch: Arch, bytes: &[u8], start_pos: usize) -> Result<usize, LdeError> {
    let mut cursor = Cursor::new(bytes, start_pos);
    let mut current_op_info = CurrentOpInfo::default();

    const LEGACY_PREFIXES: [u8; 9] = [0xF0, 0xF2, 0xF3, 0x2E, 0x36, 0x3E, 0x26, 0x64, 0x65];
    loop {
        let byte = cursor.get_current_u8()?;
        match byte {
            0x66 => current_op_info.operand_size_override = true,
            0x67 => current_op_info.address_size_override = true,
            b if LEGACY_PREFIXES.contains(&b) => {}
            _ => break,
        }
        cursor.pos += 1;
        if cursor.pos - start_pos >= 15 {
            return Err(LdeError::FailedToFindLength);
        }
    }

    // Check REX in 64bit Only REX.W (bit 3) affects instruction length
    if arch == Arch::X86_64 {
        let byte = cursor.get_current_u8()?;
        if matches!(byte, 0x40..=0x4F) {
            current_op_info.rex_w = (byte & 0b1000) != 0;
            cursor.pos += 1;
            if cursor.pos - start_pos >= 15 {
                return Err(LdeError::FailedToFindLength);
            }
        }
    }

    let op1 = cursor.get_current_u8()?;
    cursor.pos += 1;

    let spec = if op1 == 0x0F {
        let op2 = cursor.get_current_u8()?;
        cursor.pos += 1;
        match op2 {
            0x38 => {
                let op3 = cursor.get_current_u8()?;
                cursor.pos += 1;
                lookup_three_byte_38_spec(op3)
            }
            0x3A => {
                let op3 = cursor.get_current_u8()?;
                cursor.pos += 1;
                lookup_three_byte_3a_spec(op3)
            }
            _ => lookup_two_byte_spec(op2),
        }
    } else {
        lookup_one_byte_spec(arch, op1)
    }
    .ok_or(LdeError::FailedToFindLength)?;

    let mut imm_kind = spec.imm;

    if spec.has_modrm {
        let modrm = cursor.get_current_u8()?;
        cursor.pos += 1;

        let md = modrm >> 6;
        let reg = (modrm >> 3) & 0b111;
        let rm = modrm & 0b111;

        imm_kind = match imm_kind {
            ImmKind::Group3Imm8 => {
                if reg <= 1 {
                    ImmKind::Imm8
                } else {
                    ImmKind::None
                }
            }
            ImmKind::Group3ImmZ => {
                if reg <= 1 {
                    ImmKind::ImmZ
                } else {
                    ImmKind::None
                }
            }
            other => other,
        };

        if md != 0b11 {
            if arch == Arch::X86 && current_op_info.address_size_override {
                match md {
                    0b00 if rm == 0b110 => cursor.skip(2)?,
                    0b01 => cursor.skip(1)?,
                    0b10 => cursor.skip(2)?,
                    _ => {}
                }
            } else {
                let mut has_sib_disp32 = false;
                if rm == 0b100 {
                    let sib = cursor.get_current_u8()?;
                    cursor.pos += 1;
                    if md == 0b00 && (sib & 0b111) == 0b101 {
                        has_sib_disp32 = true;
                    }
                }

                match md {
                    0b00 if rm == 0b101 || has_sib_disp32 => cursor.skip(4)?,
                    0b01 => cursor.skip(1)?,
                    0b10 => cursor.skip(4)?,
                    _ => {}
                }
            }
        }
    }

    let imm_len = match imm_kind {
        ImmKind::None | ImmKind::Group3Imm8 | ImmKind::Group3ImmZ => 0,
        ImmKind::Imm8 => 1,
        ImmKind::Imm16 => 2,
        ImmKind::ImmZ => {
            if current_op_info.operand_size_override {
                2
            } else {
                4
            }
        }
        ImmKind::ImmV => {
            if current_op_info.rex_w {
                8
            } else if current_op_info.operand_size_override {
                2
            } else {
                4
            }
        }
        ImmKind::Moffs => match (arch, current_op_info.address_size_override) {
            (Arch::X86_64, false) => 8,
            (Arch::X86_64, true) | (Arch::X86, false) => 4,
            (Arch::X86, true) => 2,
        },
        ImmKind::FarPtr => {
            if current_op_info.operand_size_override {
                4
            } else {
                6
            }
        }
        ImmKind::Enter => 3,
    };

    cursor.skip(imm_len)?;

    let len = cursor.pos - start_pos;
    if len > 15 {
        return Err(LdeError::FailedToFindLength);
    }
    Ok(len)
}
