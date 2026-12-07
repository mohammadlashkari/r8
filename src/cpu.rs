use crate::instruction::Instruction;
use crate::memory::Memory;
use crate::register::Reg;
use anyhow::{Result, anyhow};

/// Where `load_program` puts the program and starts PC.
pub const PROGRAM_START: u16 = 256;
/// Trap code that prints A as a character.
pub const TRAP_PRINT_CHAR: u8 = 32;

#[derive(Debug, Default)]
pub struct Cpu {
    pub a: u8,
    pub b: u8,
    pub halted: bool,
    pub mem: Memory,
    pub pc: u16,
    pub zero: bool,
}

impl Cpu {
    pub fn run_program(&mut self, program: &[u8]) -> Result<()> {
        self.load_program(program)?;
        self.run()
    }

    pub fn run(&mut self) -> Result<()> {
        while !self.halted {
            self.step()?;
        }
        Ok(())
    }

    pub fn step(&mut self) -> Result<()> {
        let mut code = self.mem.reader(self.pc);
        let instruction =
            Instruction::decode(&mut code).map_err(|e| anyhow!("{e} at address {}", self.pc))?;
        // PC moves only once the whole instruction has decoded, so on an
        // error it still points at the bad instruction.
        self.pc = code.addr;
        self.execute(instruction);
        Ok(())
    }

    fn execute(&mut self, instruction: Instruction) {
        use Instruction::*;
        match instruction {
            Halt => self.halted = true,
            Inc(reg) => self.set_register(reg, self.get_register(reg).wrapping_add(1)),
            Dec(reg) => self.set_register(reg, self.get_register(reg).wrapping_sub(1)),
            LdA(operand) => self.set_register(Reg::A, operand),
            LdB(operand) => self.set_register(Reg::B, operand),
            AddA(operand) => self.set_register(Reg::A, self.a.wrapping_add(operand)),
            CmpA(operand) => self.zero = self.a == operand,
            Jmp(addr) => self.pc = addr,
            Bra(displacement) => self.branch(displacement),
            Beq(displacement) => {
                if self.zero {
                    self.branch(displacement);
                }
            }
            Trap(TRAP_PRINT_CHAR) => print!("{}", char::from(self.a)),
            // No other trap codes are defined yet.
            Trap(_) => {}
        }
    }

    /// Every instruction that writes a register goes through here, so the
    /// zero flag can't fall out of step with it.
    fn set_register(&mut self, reg: Reg, value: u8) {
        match reg {
            Reg::A => self.a = value,
            Reg::B => self.b = value,
        }
        self.zero = value == 0;
    }

    fn get_register(&self, reg: Reg) -> u8 {
        match reg {
            Reg::A => self.a,
            Reg::B => self.b,
        }
    }

    fn branch(&mut self, displacement: u8) {
        self.pc = self.pc.wrapping_add(u16::from(displacement));
    }

    /// Copies `program` to `PROGRAM_START` and points PC at it, ready to run.
    pub fn load_program(&mut self, program: &[u8]) -> Result<()> {
        self.mem.load(PROGRAM_START, program)?;
        self.pc = PROGRAM_START;
        self.halted = false;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instruction::{Instruction::*, assemble};

    /// Assembles `program`, runs it until `halt`, and returns the CPU.
    fn run(program: &[Instruction]) -> Cpu {
        let mut cpu = Cpu::default();
        cpu.run_program(&assemble(program)).unwrap();
        cpu
    }

    #[test]
    fn default_correctly_initialises_cpu() {
        let cpu = Cpu::default();
        assert_eq!(cpu.a, 0, "wrong initial A");
        assert_eq!(cpu.b, 0, "wrong initial B");
        assert_eq!(cpu.pc, 0, "wrong initial PC");
        assert!(!cpu.zero, "wrong initial ZERO flag");
        assert!(!cpu.halted, "CPU starts halted");
        assert_eq!(cpu.mem.read(0), 0, "wrong memory contents");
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
        let cpu = run(&[Inc(Reg::A), Halt]);
        assert_eq!(cpu.a, 1, "wrong A after `inc a`");
    }

    #[test]
    fn dec_instruction_decrements_a() {
        let cpu = run(&[Inc(Reg::A), Inc(Reg::A), Dec(Reg::A), Halt]);
        assert_eq!(cpu.a, 1, "wrong A after `dec a`");
    }

    #[test]
    fn a_wraps_around_from_255_to_0() {
        let cpu = run(&[LdA(255), Inc(Reg::A), Halt]);
        assert_eq!(cpu.a, 0, "wrong A after `inc a` past 255");
    }

    #[test]
    fn a_wraps_around_from_0_to_255() {
        let cpu = run(&[Dec(Reg::A), Halt]);
        assert_eq!(cpu.a, 255, "wrong A after `dec a` below 0");
    }

    #[test]
    fn inc_b_increments_b() {
        let cpu = run(&[Inc(Reg::B), Halt]);
        assert_eq!(cpu.b, 1, "wrong B after `inc b`");
    }

    #[test]
    fn dec_b_decrements_b() {
        let cpu = run(&[Inc(Reg::B), Inc(Reg::B), Dec(Reg::B), Halt]);
        assert_eq!(cpu.b, 1, "wrong B after `dec b`");
    }

    #[test]
    fn b_wraps_around_from_255_to_0() {
        let cpu = run(&[LdB(255), Inc(Reg::B), Halt]);
        assert_eq!(cpu.b, 0, "wrong B after `inc b` past 255");
    }

    #[test]
    fn b_wraps_around_from_0_to_255() {
        let cpu = run(&[Dec(Reg::B), Halt]);
        assert_eq!(cpu.b, 255, "wrong B after `dec b` below 0");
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
        let cpu = run(&[Inc(Reg::A), Halt]);
        assert_eq!(cpu.a, 1, "wrong A after `inc a`");
        assert_eq!(cpu.pc, PROGRAM_START + 2, "wrong PC after run()");
        assert!(cpu.halted, "CPU not halted after `halt`");
    }

    #[test]
    fn ld_loads_operand() {
        let cpu = run(&[LdA(10), LdB(20), Halt]);
        assert_eq!(cpu.a, 10, "wrong A after `ld a, 10`");
        assert_eq!(cpu.b, 20, "wrong B after `ld b, 20`");
        assert_eq!(cpu.pc, PROGRAM_START + 5, "wrong PC after run()");
    }

    #[test]
    fn ld_b_sets_zero_flag_when_operand_is_zero() {
        let cpu = run(&[LdA(1), LdB(0), Halt]);
        assert!(cpu.zero, "wrong ZERO flag after `ld b, 0`");
    }

    #[test]
    fn ld_b_clears_zero_flag_when_operand_is_not_zero() {
        let cpu = run(&[LdA(0), LdB(5), Halt]);
        assert!(!cpu.zero, "wrong ZERO flag after `ld b, 5`");
    }

    #[test]
    fn add_adds_operand_to_a() {
        let cpu = run(&[LdA(42), AddA(10), Halt]);
        assert_eq!(cpu.a, 52, "wrong A after `add a, 10`");
        assert_eq!(cpu.pc, PROGRAM_START + 5, "wrong PC after run()");
    }

    #[test]
    fn add_sets_zero_flag_when_a_wraps_to_zero() {
        let cpu = run(&[LdA(255), AddA(1), Halt]);
        assert!(cpu.zero, "wrong ZERO flag after 255 + 1");
    }

    #[test]
    fn add_clears_zero_flag_when_a_is_not_zero() {
        let cpu = run(&[LdA(0), AddA(5), Halt]);
        assert!(!cpu.zero, "wrong ZERO flag after 0 + 5");
    }

    #[test]
    fn jmp_jumps_to_new_address() {
        // Lands on the second `halt`; without the jump, the first one stops it.
        let cpu = run(&[Jmp(PROGRAM_START + 4), Halt, Halt]);
        assert_eq!(cpu.pc, PROGRAM_START + 5, "wrong PC after `jmp`");
    }

    #[test]
    fn illegal_opcode_is_an_error() {
        let mut program = assemble(&[Inc(Reg::A)]);
        program.push(99);
        let mut cpu = Cpu::default();
        let err = cpu.run_program(&program).unwrap_err();
        assert_eq!(
            err.to_string(),
            "illegal opcode 99 at address 257",
            "wrong error for illegal opcode"
        );
    }

    #[test]
    fn illegal_opcode_leaves_pc_on_it() {
        let mut program = assemble(&[Inc(Reg::A)]);
        program.push(99);
        let mut cpu = Cpu::default();
        cpu.run_program(&program).unwrap_err();
        assert_eq!(cpu.pc, PROGRAM_START + 1, "PC moved past the bad opcode");
    }

    #[test]
    fn bra_always_branches() {
        let cpu = run(&[
            Bra(1),
            Halt,
            Halt, // can't get here except by branching
        ]);
        assert_eq!(cpu.pc, PROGRAM_START + 4, "wrong PC after `bra 1`");
    }

    #[test]
    fn cmp_sets_zero_flag_if_operand_equal() {
        let cpu = run(&[LdA(100), CmpA(100), Halt]);
        assert!(cpu.zero, "wrong ZERO flag after `cmp a, 100`");
    }

    #[test]
    fn cmp_clears_zero_flag_if_operand_not_equal() {
        let cpu = run(&[LdA(100), CmpA(1), Halt]);
        assert!(!cpu.zero, "wrong ZERO flag after `cmp a, 1`");
    }

    #[test]
    fn zero_flag_is_set_if_accumulator_is_zero() {
        let cpu = run(&[Inc(Reg::A), Dec(Reg::A), Halt]);
        assert!(cpu.zero, "wrong ZERO flag");
    }

    #[test]
    fn zero_flag_is_set_if_b_is_zero() {
        let cpu = run(&[Inc(Reg::B), Dec(Reg::B), Halt]);
        assert!(cpu.zero, "wrong ZERO flag after `dec b` to 0");
    }

    #[test]
    fn beq_does_not_take_branch_if_zero_flag_clear() {
        let cpu = run(&[LdA(1), Beq(1), Halt, Halt]);
        assert_eq!(cpu.pc, PROGRAM_START + 5, "wrong PC");
    }

    #[test]
    fn beq_takes_branch_if_zero_flag_set() {
        let cpu = run(&[LdA(0), Beq(1), Halt, Halt]);
        assert_eq!(cpu.pc, PROGRAM_START + 6, "wrong PC");
    }
}
