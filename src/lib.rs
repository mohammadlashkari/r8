use std::io::{self, Write};

pub const MEM_LEN: usize = 65_535;
pub const INC_A: u8 = 48;
pub const DEC_A: u8 = 64;
pub const ADD_A: u8 = 80;
pub const LD_A: u8 = 16;
pub const HALT: u8 = 0;

#[derive(Debug)]
pub struct Cpu {
    pub a: u8,
    pub mem: [u8; MEM_LEN],
    pub pc: u16,
}

impl Default for Cpu {
    fn default() -> Self {
        Self {
            a: 0,
            mem: [0; MEM_LEN],
            pc: 0,
        }
    }
}

impl Cpu {
    pub fn run(&mut self) {
        while self.step() {}
    }

    pub fn step(&mut self) -> bool {
        let opcode = self.fetch();
        match opcode {
            HALT => return false,
            INC_A => self.a = self.a.wrapping_add(1),
            DEC_A => self.a = self.a.wrapping_sub(1),
            LD_A => {
                let operand = self.fetch();
                self.a = operand;
            }
            ADD_A => {
                let operand = self.fetch();
                self.a = self.a.wrapping_add(operand);
            }
            _ => {}
        }

        true
    }

    fn fetch(&mut self) -> u8 {
        let address = usize::from(self.pc);
        let value = self.mem.get(address).copied().unwrap_or_default();
        self.pc = self.pc.wrapping_add(1);
        value
    }

    pub fn monitor(&mut self) -> io::Result<()> {
        println!("   PC  A");
        let mut buf = String::new();
        loop {
            print!("{:05} {:02} >", self.pc, self.a);
            io::stdout().flush()?;

            if io::stdin().read_line(&mut buf)? == 0 {
                break;
            }
            self.step();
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
        assert_eq!(*cpu.mem.first().unwrap(), 0, "wrong memory contents");
    }

    #[test]
    fn step_increments_pc() {
        let mut cpu = Cpu::default();
        cpu.step();
        assert_eq!(cpu.pc, 1, "wrong PC after step()");
        cpu.step();
        assert_eq!(cpu.pc, 2, "wrong PC after step()");
    }

    #[test]
    fn inc_instruction_increments_a() {
        let mut cpu = Cpu::default();
        cpu.mem[0] = INC_A;
        cpu.step();
        assert_eq!(cpu.a, 1, "wrong A after `inc a`");
    }

    #[test]
    fn dec_instruction_decrements_a() {
        let mut cpu = Cpu::default();
        cpu.mem[0] = INC_A;
        cpu.step();
        cpu.mem[1] = INC_A;
        cpu.step();

        cpu.mem[2] = DEC_A;
        cpu.step();
        assert_eq!(cpu.a, 1, "wrong A after `dec a`");

        cpu.mem[3] = DEC_A;
        cpu.step();
        assert_eq!(cpu.a, 0, "wrong A after `dec a`");
    }

    #[test]
    fn a_wraps_around_from_255_to_0() {
        let mut cpu = Cpu::default();
        cpu.a = 255;
        cpu.mem[0] = INC_A;
        cpu.step();
        assert_eq!(cpu.a, 0, "wrong A after `inc a` past 255");
    }

    #[test]
    fn pc_wraps_around_from_65535_to_0() {
        let mut cpu = Cpu::default();
        cpu.pc = 65_535;
        cpu.step();
        assert_eq!(cpu.pc, 0, "wrong PC after 65_535");
    }

    #[test]
    fn memory_is_bytes() {
        let mut cpu = Cpu::default();
        cpu.mem[0] = 0_u8;
        assert_eq!(cpu.mem[0], 0, "wrong memory contents");
    }

    #[test]
    fn run_runs_until_halt() {
        let mut cpu = Cpu::default();
        cpu.mem[0] = INC_A;
        cpu.mem[1] = HALT;
        cpu.run();
        assert_eq!(cpu.pc, 2, "wrong PC after `halt`");
    }

    #[test]
    fn ld_load_operand_to_a() {
        let mut cpu = Cpu::default();
        cpu.mem[0] = LD_A;
        cpu.mem[1] = 10;
        cpu.step();
        assert_eq!(cpu.a, 10, "wrong A after `ld a, 10`");
        assert_eq!(cpu.pc, 2, "wrong PC after step()");
    }

    #[test]
    fn add_adds_operand_to_a() {
        let mut cpu = Cpu::default();
        cpu.a = 42;
        cpu.mem[0] = ADD_A;
        cpu.mem[1] = 10;
        cpu.mem[2] = HALT;
        cpu.run();
        assert_eq!(cpu.a, 52, "wrong A after `add a, 10`");
        assert_eq!(cpu.pc, 3, "wrong PC after run()");
    }
}
