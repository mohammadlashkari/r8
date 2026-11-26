use std::io::{self, Write};

#[derive(Debug)]
pub struct Cpu {
    pub a: u8,
    pub mem: [u8; 65536],
    pub pc: u16,
}

impl Default for Cpu {
    fn default() -> Self {
        Self {
            a: 0,
            mem: [0; 65536],
            pc: 0,
        }
    }
}

impl Cpu {
    pub fn step(&mut self) {
        let addr = usize::from(self.pc);
        let opcode = self.mem.get(addr).copied().unwrap_or_default();

        self.pc = self.pc.wrapping_add(1);

        // inc a
        if opcode == 48 {
            self.a = self.a.wrapping_add(1);
        }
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
        cpu.mem[0] = 48;
        cpu.step();
        assert_eq!(cpu.a, 1, "wrong A after `inc a`");
    }

    #[test]
    fn a_wraps_around_from_255_to_0() {
        let mut cpu = Cpu::default();
        cpu.a = 255;
        cpu.mem[0] = 48;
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
}
