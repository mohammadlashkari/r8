use crate::register::Reg;
use anyhow::{Context, Error, Result, anyhow, bail};
use std::{fmt, str::FromStr};

// Register instructions: the high nibble is the kind, the low nibble the
// register (`u8::from(Reg)`). Each constant is the kind with register 0.
const LD: u8 = 0x10;
const INC: u8 = 0x30;
const DEC: u8 = 0x40;
const ADD: u8 = 0x50;
const SUB: u8 = 0x60;
const CMP: u8 = 0x70;
const AND: u8 = 0x80;

const KIND_MASK: u8 = 0b1111_0000;
const REG_MASK: u8 = 0b0000_1111;

// Whole-byte opcodes: the low nibble picks the instruction, not a register.
const HALT: u8 = 0x00;
const SEC: u8 = 0x03;
const CLC: u8 = 0x04;
const BRA: u8 = 0xF0;
const BEQ: u8 = 0xF1;
const BNE: u8 = 0xF2;
const BCS: u8 = 0xF3;
const BCC: u8 = 0xF4;
const JMP: u8 = 0xF7;
const TRAP: u8 = 0xF9;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Instruction {
    Halt,
    Sec,
    Clc,
    Inc(Reg),
    Dec(Reg),
    Ld(Reg, u8),
    Add(Reg, u8),
    Sub(Reg, u8),
    Cmp(Reg, u8),
    And(Reg, u8),
    Jmp(u16),
    Bra(i8),
    Beq(i8),
    Bne(i8),
    Bcs(i8),
    Bcc(i8),
    Trap(u8),
}

impl Instruction {
    /// Reads one instruction, taking only the bytes it needs.
    pub fn decode(bytes: &mut impl Iterator<Item = u8>) -> Result<Self> {
        let opcode = bytes.next().context("no opcode to decode")?;
        let mut operand = || {
            bytes
                .next()
                .with_context(|| format!("missing operand for opcode {opcode}"))
        };

        let instruction = match opcode {
            HALT => Self::Halt,
            SEC => Self::Sec,
            CLC => Self::Clc,
            JMP => Self::Jmp(u16::from_le_bytes([operand()?, operand()?])),
            // Branch displacements are signed bytes: 0xFE is -2.
            BRA => Self::Bra(operand()?.cast_signed()),
            BEQ => Self::Beq(operand()?.cast_signed()),
            BNE => Self::Bne(operand()?.cast_signed()),
            BCS => Self::Bcs(operand()?.cast_signed()),
            BCC => Self::Bcc(operand()?.cast_signed()),
            TRAP => Self::Trap(operand()?),
            // Anything else should be a register instruction: the high
            // nibble is its kind, the low nibble its register.
            _ => {
                let kind = opcode & KIND_MASK;
                // `ok()`, not `?`: a bad register makes the whole opcode
                // illegal, so it falls through to the same error below.
                let reg = Reg::try_from(opcode & REG_MASK).ok();
                match (kind, reg) {
                    (INC, Some(reg)) => Self::Inc(reg),
                    (DEC, Some(reg)) => Self::Dec(reg),
                    (LD, Some(reg)) => Self::Ld(reg, operand()?),
                    (ADD, Some(reg)) => Self::Add(reg, operand()?),
                    (SUB, Some(reg)) => Self::Sub(reg, operand()?),
                    (CMP, Some(reg)) => Self::Cmp(reg, operand()?),
                    (AND, Some(reg)) => Self::And(reg, operand()?),
                    _ => bail!("illegal opcode {opcode}"),
                }
            }
        };

        Ok(instruction)
    }

    /// Appends this instruction's machine code to `out`.
    pub fn encode(self, out: &mut Vec<u8>) {
        out.push(self.opcode());
        match self {
            Self::Halt | Self::Sec | Self::Clc | Self::Inc(_) | Self::Dec(_) => {}
            Self::Ld(_, n)
            | Self::Add(_, n)
            | Self::Sub(_, n)
            | Self::Cmp(_, n)
            | Self::And(_, n)
            | Self::Trap(n) => out.push(n),
            Self::Bra(n) | Self::Beq(n) | Self::Bne(n) | Self::Bcs(n) | Self::Bcc(n) => {
                out.push(n.cast_unsigned())
            }
            Self::Jmp(addr) => out.extend(addr.to_le_bytes()),
        }
    }

    fn opcode(self) -> u8 {
        match self {
            Self::Halt => HALT,
            Self::Sec => SEC,
            Self::Clc => CLC,
            Self::Inc(reg) => INC | u8::from(reg),
            Self::Dec(reg) => DEC | u8::from(reg),
            Self::Ld(reg, _) => LD | u8::from(reg),
            Self::Add(reg, _) => ADD | u8::from(reg),
            Self::Sub(reg, _) => SUB | u8::from(reg),
            Self::Cmp(reg, _) => CMP | u8::from(reg),
            Self::And(reg, _) => AND | u8::from(reg),
            Self::Jmp(_) => JMP,
            Self::Bra(_) => BRA,
            Self::Beq(_) => BEQ,
            Self::Bne(_) => BNE,
            Self::Bcs(_) => BCS,
            Self::Bcc(_) => BCC,
            Self::Trap(_) => TRAP,
        }
    }
}

impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Halt => write!(f, "halt"),
            Self::Sec => write!(f, "sec"),
            Self::Clc => write!(f, "clc"),
            Self::Inc(reg) => write!(f, "inc {reg}"),
            Self::Dec(reg) => write!(f, "dec {reg}"),
            Self::Ld(reg, operand) => write!(f, "ld {reg}, {operand}"),
            Self::Add(reg, operand) => write!(f, "add {reg}, {operand}"),
            Self::Sub(reg, operand) => write!(f, "sub {reg}, {operand}"),
            Self::Cmp(reg, operand) => write!(f, "cmp {reg}, {operand}"),
            Self::And(reg, operand) => write!(f, "and {reg}, {operand}"),
            Self::Jmp(addr) => write!(f, "jmp {addr}"),
            Self::Bra(displacement) => write!(f, "bra {displacement}"),
            Self::Beq(displacement) => write!(f, "beq {displacement}"),
            Self::Bne(displacement) => write!(f, "bne {displacement}"),
            Self::Bcs(displacement) => write!(f, "bcs {displacement}"),
            Self::Bcc(displacement) => write!(f, "bcc {displacement}"),
            Self::Trap(operand) => write!(f, "trap {operand}"),
        }
    }
}

/// Parses one instruction, written the way `Display` shows it.
impl FromStr for Instruction {
    type Err = Error;

    fn from_str(line: &str) -> Result<Self> {
        let line = line.trim();
        let (mnemonic, operands): (&str, Vec<&str>) = match line.split_once(char::is_whitespace) {
            // "ld a, 7": split the rest at commas, trim each piece.
            Some((mnemonic, rest)) => (mnemonic, rest.split(',').map(str::trim).collect()),
            // "halt": the whole line is the mnemonic, no operands.
            None => (line, Vec::new()),
        };

        let instruction = match (mnemonic, operands.as_slice()) {
            ("halt", []) => Self::Halt,
            ("sec", []) => Self::Sec,
            ("clc", []) => Self::Clc,
            ("inc", [reg]) => Self::Inc(reg.parse()?),
            ("dec", [reg]) => Self::Dec(reg.parse()?),
            ("ld", [reg, operand]) => Self::Ld(reg.parse()?, number(operand)?),
            ("add", [reg, operand]) => Self::Add(reg.parse()?, number(operand)?),
            ("sub", [reg, operand]) => Self::Sub(reg.parse()?, number(operand)?),
            ("cmp", [reg, operand]) => Self::Cmp(reg.parse()?, number(operand)?),
            ("and", [reg, operand]) => Self::And(reg.parse()?, number(operand)?),
            ("jmp", [addr]) => Self::Jmp(number(addr)?),
            ("bra", [displacement]) => Self::Bra(number(displacement)?),
            ("beq", [displacement]) => Self::Beq(number(displacement)?),
            ("bne", [displacement]) => Self::Bne(number(displacement)?),
            ("bcs", [displacement]) => Self::Bcs(number(displacement)?),
            ("bcc", [displacement]) => Self::Bcc(number(displacement)?),
            ("trap", [operand]) => Self::Trap(number(operand)?),
            _ => bail!("unknown instruction {line:?}"),
        };

        Ok(instruction)
    }
}

/// Parses a decimal operand. Fails if it doesn't fit in `T`, so `ld a, 256`
/// is an error, not a wrap to 0.
fn number<T: FromStr>(text: &str) -> Result<T> {
    text.parse()
        .ok()
        .with_context(|| format!("invalid number {text:?}"))
}

/// Parses assembly source: one instruction per line
/// Blank lines are skipped, and `;` starts a comment.
pub fn parse_program(source: &str) -> Result<Vec<Instruction>> {
    let mut program = Vec::new();
    for (index, line) in source.lines().enumerate() {
        let (code, _comment) = line.split_once(';').unwrap_or((line, ""));
        if code.trim().is_empty() {
            continue;
        }
        let instruction = code
            .parse::<Instruction>()
            .map_err(|e| anyhow!("line {}: {e}", index + 1))?;
        program.push(instruction);
    }
    Ok(program)
}

/// Turns a list of instructions into machine code.
pub fn assemble(program: &[Instruction]) -> Vec<u8> {
    let mut code = Vec::new();
    for instruction in program {
        instruction.encode(&mut code);
    }
    code
}

/// Returns the program as assembly source, one instruction per line, with
/// its address in a comment. `origin` is the address the program is loaded at.
/// A byte that isn't a valid instruction is shown as `??? <byte>` and skipped.
pub fn disassemble(program: &[u8], origin: u16) -> String {
    let mut disasm = String::new();
    let mut bytes = program.iter().copied();
    while bytes.len() > 0 {
        let offset = program.len() - bytes.len();
        let text = match Instruction::decode(&mut bytes) {
            Ok(instruction) => instruction.to_string(),
            Err(_) => {
                // A failed decode may have read past the bad byte: skip only that one.
                bytes = program[offset + 1..].iter().copied();
                format!("??? {}", program[offset])
            }
        };
        let addr = usize::from(origin) + offset;
        disasm.push_str(&format!("{text:<16}; {addr:05}\n"));
    }
    disasm
}

#[cfg(test)]
mod tests {
    use super::Instruction::*;
    use super::*;

    // One of each instruction. `all_lists_every_opcode` fails if a new
    // opcode is missing from here. `Bne` goes backward, so the round-trip
    // tests cover a negative displacement.
    const ALL: [Instruction; 24] = [
        Halt,
        Sec,
        Clc,
        Inc(Reg::A),
        Inc(Reg::B),
        Dec(Reg::A),
        Dec(Reg::B),
        Ld(Reg::A, 7),
        Ld(Reg::B, 7),
        Add(Reg::A, 7),
        Add(Reg::B, 7),
        Sub(Reg::A, 7),
        Sub(Reg::B, 7),
        Cmp(Reg::A, 7),
        Cmp(Reg::B, 7),
        And(Reg::A, 7),
        And(Reg::B, 7),
        Jmp(0x1234),
        Bra(7),
        Beq(7),
        Bne(-7),
        Bcs(7),
        Bcc(7),
        Trap(7),
    ];

    /// Never called. Its match has no `_` arm, so a new `Instruction`
    /// variant breaks the build here, as a reminder to add it to `ALL`.
    #[allow(dead_code)]
    fn all_needs_updating(instruction: Instruction) {
        match instruction {
            Halt | Sec | Clc | Inc(_) | Dec(_) | Ld(..) | Add(..) | Sub(..) | Cmp(..) | And(..)
            | Jmp(_) | Bra(_) | Beq(_) | Bne(_) | Bcs(_) | Bcc(_) | Trap(_) => {}
        }
    }

    #[test]
    fn decode_reverses_encode() {
        let mut bytes = assemble(&ALL).into_iter();
        for instruction in ALL {
            assert_eq!(Instruction::decode(&mut bytes).unwrap(), instruction);
        }
        assert_eq!(bytes.next(), None, "bytes left over at the end");
    }

    #[test]
    fn all_lists_every_opcode() {
        // `decode_reverses_encode` only checks what ALL lists, so this makes
        // sure a new instruction can't be left out of it.
        let mut listed = ALL.map(Instruction::opcode);
        listed.sort();
        // The zeros stand in for operands: no instruction needs more than two.
        let decodable: Vec<u8> = (0..=u8::MAX)
            .filter(|&opcode| Instruction::decode(&mut [opcode, 0, 0].into_iter()).is_ok())
            .collect();
        assert_eq!(decodable, listed, "decode and ALL disagree on the opcodes");
    }

    #[test]
    fn display_shows_assembly_syntax() {
        let cases = [
            (Halt, "halt"),
            (Sec, "sec"),
            (Clc, "clc"),
            (Inc(Reg::A), "inc a"),
            (Inc(Reg::B), "inc b"),
            (Dec(Reg::A), "dec a"),
            (Dec(Reg::B), "dec b"),
            (Ld(Reg::A, 10), "ld a, 10"),
            (Ld(Reg::B, 10), "ld b, 10"),
            (Add(Reg::A, 5), "add a, 5"),
            (Add(Reg::B, 5), "add b, 5"),
            (Sub(Reg::A, 5), "sub a, 5"),
            (Sub(Reg::B, 5), "sub b, 5"),
            (Cmp(Reg::A, 1), "cmp a, 1"),
            (Cmp(Reg::B, 1), "cmp b, 1"),
            (And(Reg::A, 5), "and a, 5"),
            (And(Reg::B, 5), "and b, 5"),
            (Jmp(258), "jmp 258"),
            (Bra(10), "bra 10"),
            (Beq(4), "beq 4"),
            (Bne(-2), "bne -2"),
            (Bcs(4), "bcs 4"),
            (Bcc(4), "bcc 4"),
            (Trap(32), "trap 32"),
        ];
        for (instruction, text) in cases {
            assert_eq!(instruction.to_string(), text);
        }
    }

    #[test]
    fn decode_rejects_invalid_code() {
        let cases: [(&[u8], &str); 5] = [
            (&[], "no opcode to decode"),
            (&[99], "illegal opcode 99"),
            (&[LD | 2], "illegal opcode 18"), // a real kind, but no register 2
            (&[LD], "missing operand for opcode 16"),
            (&[JMP, 1], "missing operand for opcode 247"),
        ];
        for (code, want) in cases {
            let err = Instruction::decode(&mut code.iter().copied()).unwrap_err();
            assert_eq!(err.to_string(), want, "wrong error for {code:?}");
        }
    }

    #[test]
    fn disassemble_lists_every_instruction() {
        let mut program = assemble(&[Ld(Reg::A, 10), Jmp(258), Halt]);
        program.extend([99, LD]); // illegal opcode, then `ld a` with no operand
        let want = "\
ld a, 10        ; 00256
jmp 258         ; 00258
halt            ; 00261
??? 99          ; 00262
??? 16          ; 00263
";
        assert_eq!(disassemble(&program, 256), want);
    }

    #[test]
    fn disassemble_shows_every_byte_of_a_cut_off_instruction() {
        // `jmp` needs two operand bytes but gets one: both bytes still show.
        let want = "\
??? 247         ; 00256
??? 5           ; 00257
";
        assert_eq!(disassemble(&[JMP, 5], 256), want);
    }

    #[test]
    fn parse_reverses_display() {
        for instruction in ALL {
            let text = instruction.to_string();
            assert_eq!(
                text.parse::<Instruction>().unwrap(),
                instruction,
                "{text:?}"
            );
        }
    }

    #[test]
    fn parse_ignores_extra_whitespace() {
        for text in ["  ld   a ,  7  ", "ld\ta,7"] {
            assert_eq!(
                text.parse::<Instruction>().unwrap(),
                Ld(Reg::A, 7),
                "{text:?}"
            );
        }
    }

    #[test]
    fn parse_rejects_invalid_assembly() {
        let cases = [
            ("nop", r#"unknown instruction "nop""#),
            ("ld c, 5", r#"unknown register "c""#), // no register C
            ("inc 5", r#"unknown register "5""#),   // operand, not register
            ("ld a", r#"unknown instruction "ld a""#), // missing operand
            ("halt 1", r#"unknown instruction "halt 1""#), // extra operand
            ("ld a, 256", r#"invalid number "256""#), // too big for a byte
            ("jmp 65536", r#"invalid number "65536""#), // past the last address
            ("bra 128", r#"invalid number "128""#), // branches reach -128 to 127
        ];
        for (text, want) in cases {
            let err = text.parse::<Instruction>().unwrap_err();
            assert_eq!(err.to_string(), want, "wrong error for {text:?}");
        }
    }

    #[test]
    fn parse_program_skips_comments_and_blank_lines() {
        let source = "\
; prints H
ld a, 72   ; ASCII H

    trap 32
halt
";
        assert_eq!(
            parse_program(source).unwrap(),
            [Ld(Reg::A, 72), Trap(32), Halt]
        );
    }

    #[test]
    fn parse_program_reverses_disassemble() {
        // This is what lets `disasm` output go back through `asm`.
        let code = assemble(&ALL);
        let source = disassemble(&code, 256);
        assert_eq!(assemble(&parse_program(&source).unwrap()), code);
    }
}
