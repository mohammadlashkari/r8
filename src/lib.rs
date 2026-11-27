use anyhow::{Context, Result, bail};
use std::io::{self, Write};

pub const MEM_LEN: usize = u16::MAX as usize + 1;
pub const INC_A: u8 = 48;
pub const DEC_A: u8 = 64;
pub const ADD_A: u8 = 80;
pub const LD_A: u8 = 16;
pub const JMP: u8 = 247;
pub const BRA: u8 = 240;
pub const BEQ: u8 = 241;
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
                self.set_zero_if_accumulator_is_zero();
            }
            DEC_A => {
                self.a = self.a.wrapping_sub(1);
                self.set_zero_if_accumulator_is_zero();
            }
            LD_A => {
                let operand = self.fetch();
                self.a = operand;
                self.set_zero_if_accumulator_is_zero();
            }
            ADD_A => {
                let operand = self.fetch();
                self.a = self.a.wrapping_add(operand);
                self.set_zero_if_accumulator_is_zero();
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
            HALT => return Ok(false),
            other => bail!(
                "illegal opcode {other} at address {}",
                self.pc.wrapping_sub(1)
            ),
        }

        Ok(true)
    }

    fn fetch(&mut self) -> u8 {
        // Never out of bounds: MEM_LEN covers the whole u16 range.
        let value = self.mem[usize::from(self.pc)];
        self.pc = self.pc.wrapping_add(1);
        value
    }

    fn set_zero_if_accumulator_is_zero(&mut self) {
        if self.a == 0 {
            self.zero = true;
        }
    }

    fn load_program(&mut self, program: &[u8]) -> Result<()> {
        let mem = self
            .mem
            .get_mut(0..program.len())
            .context("program too long")?;

        mem.copy_from_slice(program);
        self.pc = 0;

        Ok(())
    }

    pub fn disassemble(code: u8) -> &'static str {
        match code {
            INC_A => "inc a",
            DEC_A => "dec a",
            HALT => "halt",
            _ => "???",
        }
    }

    pub fn monitor_program(&mut self, program: &[u8]) -> Result<()> {
        self.load_program(program)?;

        println!("   PC  A Z | NEXT");
        let mut buf = String::new();
        loop {
            let instruction = Self::disassemble(self.mem[usize::from(self.pc)]);
            print!(
                "{:05} {:02} {} | {} >",
                self.pc, self.a, self.zero as u8, instruction,
            );
            io::stdout().flush()?;

            if io::stdin().read_line(&mut buf)? == 0 {
                break;
            }
            if !self.step()? {
                println!("halted");
                break;
            }
            buf.clear();
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert_eq!(cpu.pc, 2, "wrong PC after run()");
    }

    #[test]
    fn ld_loads_operand_to_a() {
        let mut cpu = Cpu::default();
        cpu.run_program(&[LD_A, 10, HALT]).unwrap();
        assert_eq!(cpu.a, 10, "wrong A after `ld a, 10`");
        assert_eq!(cpu.pc, 3, "wrong PC after run()");
    }

    #[test]
    fn add_adds_operand_to_a() {
        let mut cpu = Cpu {
            a: 42,
            ..Default::default()
        };
        cpu.run_program(&[ADD_A, 10, HALT]).unwrap();
        assert_eq!(cpu.a, 52, "wrong A after `add a, 10`");
        assert_eq!(cpu.pc, 3, "wrong PC after run()");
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
            "illegal opcode 99 at address 1",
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
        assert_eq!(cpu.pc, 4, "wrong PC after `bra 1`");
    }

    #[test]
    fn zero_flag_is_set_if_accumulator_is_zero() {
        let mut cpu = Cpu::default();
        cpu.run_program(&[INC_A, DEC_A, HALT]).unwrap();
        assert_eq!(cpu.zero, true, "wrong ZERO flag");
    }

    #[test]
    fn beq_does_not_take_branch_if_zero_flag_clear() {
        let mut cpu = Cpu::default();
        cpu.run_program(&[LD_A, 1, BEQ, 1, HALT, HALT]).unwrap();
        assert_eq!(cpu.pc, 5, "wrong PC");
    }

    #[test]
    fn disassemble_correctly_disassembles_code() {
        struct Case {
            code: u8,
            source: &'static str,
        }
        let cases = &[
            Case {
                code: 48,
                source: "inc a",
            },
            Case {
                code: 64,
                source: "dec a",
            },
            Case {
                code: 0,
                source: "halt",
            },
        ];

        for c in cases {
            assert_eq!(
                Cpu::disassemble(c.code),
                c.source,
                "wrong disassembly {}",
                c.code
            )
        }
    }
}
