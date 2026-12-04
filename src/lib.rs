use anyhow::{Context, Result, bail};
use std::io::{self, Write};

pub const MEM_LEN: usize = u16::MAX as usize + 1;
const PROGRAM_START: u16 = 256;
pub const INC_A: u8 = 48;
pub const DEC_A: u8 = 64;
pub const ADD_A: u8 = 80;
pub const LD_A: u8 = 16;
pub const JMP: u8 = 247;
pub const BRA: u8 = 240;
pub const BEQ: u8 = 241;
pub const CMP_A: u8 = 112;
pub const TRAP: u8 = 249;
pub const HALT: u8 = 0;

#[derive(Debug)]
pub struct Cpu {
    pub a: u8,
    pub mem: [u8; MEM_LEN],
    pub pc: u16,
    pub zero: bool,
}

impl Default for Cpu {
    fn default() -> Self {
        Self {
            a: 0,
            mem: [0; MEM_LEN],
            pc: 0,
            zero: false,
        }
    }
}

impl Cpu {
    pub fn run_program(&mut self, program: &[u8]) -> Result<()> {
        self.load_program(program)?;
        self.run()?;
        Ok(())
    }

    pub fn run(&mut self) -> Result<()> {
        while self.step()? {}
        Ok(())
    }

    pub fn step(&mut self) -> Result<bool> {
        let opcode = self.fetch();
        match opcode {
            INC_A => {
                self.a = self.a.wrapping_add(1);
                self.update_zero_flag(self.a == 0);
            }
            DEC_A => {
                self.a = self.a.wrapping_sub(1);
                self.update_zero_flag(self.a == 0);
            }
            LD_A => {
                let operand = self.fetch();
                self.a = operand;
                self.update_zero_flag(self.a == 0);
            }
            ADD_A => {
                let operand = self.fetch();
                self.a = self.a.wrapping_add(operand);
                self.update_zero_flag(self.a == 0);
            }
            JMP => {
                let addr_lo = self.fetch();
                let addr_hi = self.fetch();
                let addr = u16::from_le_bytes([addr_lo, addr_hi]);
                self.pc = addr;
            }
            BRA => {
                let displacement = self.fetch();
                self.pc = self.pc.wrapping_add(u16::from(displacement));
            }
            BEQ => {
                let displacement = self.fetch();
                if self.zero {
                    self.pc = self.pc.wrapping_add(u16::from(displacement));
                }
            }
            TRAP => {
                let operad = self.fetch();
                if operad == 32 {
                    print!("{}", char::from(self.a));
                }
            }
            CMP_A => {
                let operad = self.fetch();
                self.update_zero_flag(self.a == operad);
            }

            HALT => return Ok(false),
            other => bail!(
                "illegal opcode {other} at address {}",
                self.pc.wrapping_sub(1)
            ),
        }

        Ok(true)
    }

    fn fetch(&mut self) -> u8 {
        let value = self.peek();
        self.pc = self.pc.wrapping_add(1);
        value
    }

    fn peek(&self) -> u8 {
        self.peek_at(0)
    }

    fn peek_at(&self, offset: u16) -> u8 {
        // Never out of bounds: MEM_LEN covers the whole u16 range.
        self.mem[usize::from(self.pc.wrapping_add(offset))]
    }

    fn update_zero_flag(&mut self, value: bool) {
        self.zero = value;
    }

    fn load_program(&mut self, program: &[u8]) -> Result<()> {
        let start = usize::from(PROGRAM_START);
        let end = start
            .checked_add(program.len())
            .context("program too long")?;

        let mem = self.mem.get_mut(start..end).context("program too long")?;
        mem.copy_from_slice(program);
        self.pc = PROGRAM_START;

        Ok(())
    }

    pub fn disassemble_program(program: &[u8]) -> String {
        let mut disasm = String::new();
        let mut addr = 0;
        while addr < program.len() {
            let (text, size) = Cpu::disassemble(&program[addr..])
                .unwrap_or_else(|_| (format!("??? {}", program[addr]), 1));

            disasm.push_str(&format!("{addr:05} {text}\n"));
            addr += size;
        }

        disasm
    }

    pub fn disassemble(code: &[u8]) -> Result<(String, usize)> {
        let (&opcode, rest) = code.split_first().context("no code to disassemble")?;
        let operand = |i: usize| {
            rest.get(i)
                .copied()
                .with_context(|| format!("missing operand for opcode {opcode}"))
        };

        let instruction = match opcode {
            INC_A => ("inc a".to_string(), 1),
            DEC_A => ("dec a".to_string(), 1),
            HALT => ("halt".to_string(), 1),
            LD_A => (format!("ld a, {}", operand(0)?), 2),
            BEQ => (format!("beq {}", operand(0)?), 2),
            JMP => (
                format!("jmp {}", u16::from_le_bytes([operand(0)?, operand(1)?])),
                3,
            ),
            ADD_A => (format!("add a, {}", operand(0)?), 2),
            BRA => (format!("bra {}", operand(0)?), 2),
            TRAP => (format!("trap {}", operand(0)?), 2),
            CMP_A => (format!("cmp a, {}", operand(0)?), 2),
            other => bail!("illegal opcode {other}"),
        };

        Ok(instruction)
    }

    pub fn monitor_program(&mut self, program: &[u8]) -> Result<()> {
        self.load_program(program)?;

        println!("   PC   A Z | NEXT");
        let mut buf = String::new();
        loop {
            // Next 3 bytes (longest instruction)
            let bytes = [0, 1, 2].map(|i| self.peek_at(i));
            let instruction = Self::disassemble(&bytes)
                .map(|(text, _)| text)
                .unwrap_or_else(|_| "???".to_string());

            print!(
                "{:05} {:03} {} | {} >",
                self.pc,
                self.a,
                u8::from(self.zero),
                instruction,
            );
            io::stdout().flush()?;

            if io::stdin().read_line(&mut buf)? == 0 {
                break;
            }
            if buf.trim() == "g" {
                self.run()?
            } else {
                if !self.step()? {
                    break;
                }
            }
            buf.clear();
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn to_absolute_address(offset: u16) -> u16 {
        offset + PROGRAM_START
    }

    #[test]
    fn default_correctly_initialises_cpu() {
        let cpu = Cpu::default();
        assert_eq!(cpu.a, 0, "wrong initial A");
        assert_eq!(cpu.pc, 0, "wrong initial PC");
        assert_eq!(cpu.zero, false, "wrong initial ZERO flag");
        assert_eq!(*cpu.mem.first().unwrap(), 0, "wrong memory contents");
    }

    #[test]
    fn step_increments_pc() {
        let mut cpu = Cpu::default();
        cpu.step().unwrap();
        assert_eq!(cpu.pc, 1, "wrong PC after step()");
        cpu.step().unwrap();
        assert_eq!(cpu.pc, 2, "wrong PC after step()");
    }

    #[test]
    fn inc_instruction_increments_a() {
        let mut cpu = Cpu::default();
        cpu.run_program(&[INC_A, HALT]).unwrap();
        assert_eq!(cpu.a, 1, "wrong A after `inc a`");
    }

    #[test]
    fn dec_instruction_decrements_a() {
        let mut cpu = Cpu::default();
        cpu.run_program(&[INC_A, INC_A, DEC_A, HALT]).unwrap();
        assert_eq!(cpu.a, 1, "wrong A after `dec a`");
    }

    #[test]
    fn a_wraps_around_from_255_to_0() {
        let mut cpu = Cpu {
            a: 255,
            ..Default::default()
        };
        cpu.run_program(&[INC_A, HALT]).unwrap();
        assert_eq!(cpu.a, 0, "wrong A after `inc a` past 255");
    }

    #[test]
    fn a_wraps_around_from_0_to_255() {
        let mut cpu = Cpu::default();
        cpu.run_program(&[DEC_A, HALT]).unwrap();
        assert_eq!(cpu.a, 255, "wrong A after `dec a` below 0");
    }

    #[test]
    fn pc_wraps_around_from_65535_to_0() {
        let mut cpu = Cpu {
            pc: 65_535,
            ..Default::default()
        };
        cpu.step().unwrap();
        assert_eq!(cpu.pc, 0, "wrong PC after 65_535");
    }

    #[test]
    fn run_runs_until_halted() {
        let mut cpu = Cpu::default();
        cpu.run_program(&[INC_A, HALT]).unwrap();
        assert_eq!(cpu.a, 1, "wrong A after `inc a`");
        assert_eq!(cpu.pc, to_absolute_address(2), "wrong PC after run()");
    }

    #[test]
    fn ld_loads_operand_to_a() {
        let mut cpu = Cpu::default();
        cpu.run_program(&[LD_A, 10, HALT]).unwrap();
        assert_eq!(cpu.a, 10, "wrong A after `ld a, 10`");
        assert_eq!(cpu.pc, to_absolute_address(3), "wrong PC after run()");
    }

    #[test]
    fn add_adds_operand_to_a() {
        let mut cpu = Cpu {
            a: 42,
            ..Default::default()
        };
        cpu.run_program(&[ADD_A, 10, HALT]).unwrap();
        assert_eq!(cpu.a, 52, "wrong A after `add a, 10`");
        assert_eq!(cpu.pc, to_absolute_address(3), "wrong PC after run()");
    }

    #[test]
    fn jmp_jumps_to_new_address() {
        let mut cpu = Cpu::default();
        cpu.run_program(&[JMP, 4, 0, HALT, HALT]).unwrap();
        assert_eq!(cpu.pc, 5, "wrong PC after `jmp`");
    }

    #[test]
    fn illegal_opcode_is_an_error() {
        let mut cpu = Cpu::default();
        let err = cpu.run_program(&[INC_A, 99, HALT]).unwrap_err();
        assert_eq!(
            err.to_string(),
            "illegal opcode 99 at address 257",
            "wrong error for illegal opcode"
        );
    }

    #[test]
    fn bra_always_branches() {
        let mut cpu = Cpu::default();
        cpu.run_program(&[
            BRA, 1, HALT, HALT, // can't get here except by branching
        ])
        .unwrap();
        assert_eq!(cpu.pc, to_absolute_address(4), "wrong PC after `bra 1`");
    }

    #[test]
    fn cmp_sets_zero_flag_if_operad_equal() {
        let mut cpu = Cpu::default();
        cpu.run_program(&[LD_A, 100, CMP_A, 100, HALT]).unwrap();
        assert_eq!(cpu.zero, true, "wrong ZERO flag after `cmp a, 100`");
    }

    #[test]
    fn cmp_clear_zero_flag_if_operad_not_equal() {
        let mut cpu = Cpu::default();
        cpu.run_program(&[LD_A, 100, CMP_A, 1, HALT]).unwrap();
        assert_eq!(cpu.zero, false, "wrong ZERO flag after `cmp a, 1`");
    }

    #[test]
    fn zero_flag_is_set_if_accumulator_is_zero() {
        let mut cpu = Cpu::default();
        cpu.run_program(&[INC_A, DEC_A, HALT]).unwrap();
        assert!(cpu.zero, "wrong ZERO flag");
    }

    #[test]
    fn beq_does_not_take_branch_if_zero_flag_clear() {
        let mut cpu = Cpu::default();
        cpu.run_program(&[LD_A, 1, BEQ, 1, HALT, HALT]).unwrap();
        assert_eq!(cpu.pc, to_absolute_address(5), "wrong PC");
    }

    #[test]
    fn disassemble_correctly_disassembles_code() {
        struct Case {
            code: &'static [u8],
            source: &'static str,
        }
        let cases = &[
            Case {
                code: &[INC_A],
                source: "inc a",
            },
            Case {
                code: &[DEC_A],
                source: "dec a",
            },
            Case {
                code: &[HALT],
                source: "halt",
            },
            Case {
                code: &[LD_A, 10],
                source: "ld a, 10",
            },
            Case {
                code: &[BEQ, 4],
                source: "beq 4",
            },
            Case {
                code: &[JMP, 2, 1],
                source: "jmp 258",
            },
            Case {
                code: &[BRA, 10],
                source: "bra 10",
            },
            Case {
                code: &[ADD_A, 5],
                source: "add a, 5",
            },
        ];

        for c in cases {
            let (text, size) = Cpu::disassemble(c.code).unwrap();
            assert_eq!(text, c.source, "wrong disassembly {:?}", c.code);
            assert_eq!(size, c.code.len(), "wrong size {:?}", c.code);
        }
    }

    #[test]
    fn disassemble_rejects_invalid_code() {
        struct Case {
            code: &'static [u8],
            error: &'static str,
        }
        let cases = &[
            Case {
                code: &[],
                error: "no code to disassemble",
            },
            Case {
                code: &[99],
                error: "illegal opcode 99",
            },
            Case {
                code: &[LD_A],
                error: "missing operand for opcode 16",
            },
        ];

        for c in cases {
            let err = Cpu::disassemble(c.code).unwrap_err();
            assert_eq!(err.to_string(), c.error, "wrong error for {:?}", c.code)
        }
    }

    #[test]
    fn disassemble_program_lists_every_instruction() {
        // 99 is an illegal opcode; the final LD_A is missing its operand.
        let program = [LD_A, 10, JMP, 2, 1, HALT, 99, LD_A];
        let want = "\
00000 ld a, 10
00002 jmp 258
00005 halt
00006 ??? 99
00007 ??? 16
";
        assert_eq!(Cpu::disassemble_program(&program), want);
    }
}
