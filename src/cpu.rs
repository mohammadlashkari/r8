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
    pub carry: bool,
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
            Sec => self.carry = true,
            Clc => self.carry = false,
            Inc(reg) => self.set_register(reg, self.get_register(reg).wrapping_add(1)),
            Dec(reg) => self.set_register(reg, self.get_register(reg).wrapping_sub(1)),
            Ld(reg, operand) => self.set_register(reg, operand),
            Add(reg, operand) => {
                let (value, carry1) = self.get_register(reg).overflowing_add(operand);
                let (value, carry2) = value.overflowing_add(u8::from(self.carry));

                self.set_register(reg, value);
                self.carry = carry1 || carry2;
            }

            Sub(reg, operand) => {
                let (value, borrow1) = self.get_register(reg).overflowing_sub(operand);
                let (value, borrow2) = value.overflowing_sub(u8::from(!self.carry));
                self.set_register(reg, value);
                self.carry = !(borrow1 || borrow2);
            }

            Cmp(reg, operand) => {
                let (value, borrow) = self.get_register(reg).overflowing_sub(operand);
                self.update_zero(value);
                self.carry = !borrow;
            }
            And(reg, operand) => {
                let value = self.get_register(reg) & operand;
                self.set_register(reg, value);
            }
            Jmp(addr) => self.pc = addr,
            Bra(displacement) => self.branch(displacement),
            Beq(displacement) => {
                if self.zero {
                    self.branch(displacement);
                }
            }
            Bne(displacement) => {
                if !self.zero {
                    self.branch(displacement);
                }
            }
            Bcs(displacement) => {
                if self.carry {
                    self.branch(displacement);
                }
            }
            Bcc(displacement) => {
                if !self.carry {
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
        self.update_zero(value);
    }

    fn get_register(&self, reg: Reg) -> u8 {
        match reg {
            Reg::A => self.a,
            Reg::B => self.b,
        }
    }

    fn update_zero(&mut self, value: u8) {
        self.zero = value == 0;
    }

    /// Moves PC by `displacement`, counted from the next instruction: PC
    /// already points there once the branch has decoded.
    fn branch(&mut self, displacement: i8) {
        self.pc = self.pc.wrapping_add_signed(i16::from(displacement));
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

    /// Every register. Tests that loop over it cover a new register as soon
    /// as it's added here.
    const REGISTERS: [Reg; 2] = [Reg::A, Reg::B];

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
        assert!(!cpu.carry, "wrong initial carry flag");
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
    fn inc_increments_register() {
        for reg in REGISTERS {
            let cpu = run(&[Inc(reg), Halt]);
            assert_eq!(cpu.get_register(reg), 1, "wrong {reg:?} after `inc {reg}`");
        }
    }

    #[test]
    fn dec_decrements_register() {
        for reg in REGISTERS {
            let cpu = run(&[Inc(reg), Inc(reg), Dec(reg), Halt]);
            assert_eq!(cpu.get_register(reg), 1, "wrong {reg:?} after `dec {reg}`");
        }
    }

    #[test]
    fn inc_wraps_around_from_255_to_0() {
        for reg in REGISTERS {
            let cpu = run(&[Ld(reg, 255), Inc(reg), Halt]);
            assert_eq!(
                cpu.get_register(reg),
                0,
                "wrong {reg:?} after `inc {reg}` past 255"
            );
        }
    }

    #[test]
    fn dec_wraps_around_from_0_to_255() {
        for reg in REGISTERS {
            let cpu = run(&[Dec(reg), Halt]);
            assert_eq!(
                cpu.get_register(reg),
                255,
                "wrong {reg:?} after `dec {reg}` below 0"
            );
        }
    }

    #[test]
    fn ld_loads_operand() {
        for reg in REGISTERS {
            let cpu = run(&[Ld(reg, 10), Halt]);
            assert_eq!(
                cpu.get_register(reg),
                10,
                "wrong {reg:?} after `ld {reg}, 10`"
            );
            assert_eq!(cpu.pc, PROGRAM_START + 3, "wrong PC after `ld {reg}, 10`");
        }
    }

    #[test]
    fn ld_sets_zero_flag_when_operand_is_zero() {
        for reg in REGISTERS {
            // `ld {reg}, 1` clears Z first, so only the second `ld` can set it.
            let cpu = run(&[Ld(reg, 1), Ld(reg, 0), Halt]);
            assert!(cpu.zero, "wrong ZERO flag after `ld {reg}, 0`");
        }
    }

    #[test]
    fn ld_clears_zero_flag_when_operand_is_not_zero() {
        for reg in REGISTERS {
            let cpu = run(&[Ld(reg, 0), Ld(reg, 5), Halt]);
            assert!(!cpu.zero, "wrong ZERO flag after `ld {reg}, 5`");
        }
    }

    #[test]
    fn add_adds_operand_to_register() {
        for reg in REGISTERS {
            let cpu = run(&[Ld(reg, 42), Add(reg, 10), Halt]);
            assert_eq!(
                cpu.get_register(reg),
                52,
                "wrong {reg:?} after `add {reg}, 10`"
            );
            assert_eq!(cpu.pc, PROGRAM_START + 5, "wrong PC after `add {reg}, 10`");
        }
    }

    #[test]
    fn add_sets_zero_flag_when_register_wraps_to_zero() {
        for reg in REGISTERS {
            let cpu = run(&[Ld(reg, 255), Add(reg, 1), Halt]);
            assert!(cpu.zero, "wrong ZERO flag after {reg:?} 255 + 1");
            assert!(cpu.carry, "wrong carry flag after {reg:?} 255 + 1");
        }
    }

    #[test]
    fn add_clears_zero_flag_when_register_is_not_zero() {
        for reg in REGISTERS {
            let cpu = run(&[Ld(reg, 0), Add(reg, 5), Halt]);
            assert!(!cpu.zero, "wrong ZERO flag after {reg:?} 0 + 5");
            assert!(!cpu.carry, "wrong carry flag after {reg:?} 0 + 5");
        }
    }

    #[test]
    fn add_includes_carry() {
        // Each program sets the carry it goes in with, so none depends on
        // the CPU's starting state.

        // Carry clear going in: a plain 0 + 1, no carry out.
        let cpu = run(&[Clc, Ld(Reg::A, 0), Add(Reg::A, 1), Halt]);
        assert_eq!(cpu.a, 1, "wrong A after 0 + 1 with carry clear");
        assert!(!cpu.carry, "carry not cleared");

        // Carry set going in: it adds one more, then clears.
        let cpu = run(&[Sec, Ld(Reg::A, 0), Add(Reg::A, 1), Halt]);
        assert_eq!(cpu.a, 2, "wrong A after 0 + 1 with carry set");
        assert!(!cpu.carry, "carry not cleared");

        // Operand overflows: 255 + 1 carries out.
        let cpu = run(&[Clc, Ld(Reg::A, 255), Add(Reg::A, 1), Halt]);
        assert_eq!(cpu.a, 0, "wrong A after 255 + 1 with carry clear");
        assert!(cpu.carry, "carry not set");

        // Carry-in alone overflows: 255 + 0 + 1 carries out.
        let cpu = run(&[Sec, Ld(Reg::A, 255), Add(Reg::A, 0), Halt]);
        assert_eq!(cpu.a, 0, "wrong A after 255 + 0 with carry set");
        assert!(cpu.carry, "carry not set");
    }

    #[test]
    fn sub_subtracts_operand_from_register() {
        for reg in REGISTERS {
            let cpu = run(&[Sec, Ld(reg, 42), Sub(reg, 10), Halt]);
            assert_eq!(
                cpu.get_register(reg),
                32,
                "wrong {reg:?} after `sub {reg}, 10`"
            );
            assert!(!cpu.zero, "wrong ZERO flag after {reg:?} 42 - 10");
            assert!(cpu.carry, "wrong carry flag after {reg:?} 42 - 10");
            assert_eq!(cpu.pc, PROGRAM_START + 6, "wrong PC after `sub {reg}, 10`");
        }
    }

    #[test]
    fn sub_sets_zero_flag_when_result_is_zero() {
        for reg in REGISTERS {
            let cpu = run(&[Sec, Ld(reg, 5), Sub(reg, 5), Halt]);
            assert!(cpu.zero, "wrong ZERO flag after {reg:?} 5 - 5");
            assert!(cpu.carry, "wrong carry flag after {reg:?} 5 - 5");
        }
    }

    #[test]
    fn sub_includes_borrow() {
        // Carry is an inverted borrow: clear going in subtracts one more,
        // and clear coming out means the subtraction borrowed.

        // Carry clear going in: 5 - 1 - 1, no borrow out.
        let cpu = run(&[Clc, Ld(Reg::A, 5), Sub(Reg::A, 1), Halt]);
        assert_eq!(cpu.a, 3, "wrong A after 5 - 1 with carry clear");
        assert!(cpu.carry, "carry not set");

        // Operand borrows: 0 - 1 - 1 wraps around.
        let cpu = run(&[Clc, Ld(Reg::B, 0), Sub(Reg::B, 1), Halt]);
        assert_eq!(cpu.b, 254, "wrong B after 0 - 1 with carry clear");
        assert!(!cpu.carry, "carry not cleared");

        // Operand borrows with no borrow going in: a plain 5 - 10. Carry
        // starts set, so this fails if `sub` never clears it.
        let cpu = run(&[Sec, Ld(Reg::A, 5), Sub(Reg::A, 10), Halt]);
        assert_eq!(cpu.a, 251, "wrong A after 5 - 10 with carry set");
        assert!(!cpu.carry, "carry not cleared");

        // Borrow-in alone borrows: 5 - 5 - 1 wraps around.
        let cpu = run(&[Clc, Ld(Reg::A, 5), Sub(Reg::A, 5), Halt]);
        assert_eq!(cpu.a, 255, "wrong A after 5 - 5 with carry clear");
        assert!(!cpu.carry, "carry not cleared");
    }

    #[test]
    fn sec_sets_carry_flag() {
        let cpu = run(&[Sec, Halt]);
        assert!(cpu.carry, "wrong carry flag after `sec`");
    }

    #[test]
    fn clc_clears_carry_flag() {
        // Carry starts clear, so `sec` first: without it, a `clc` that did
        // nothing would still pass.
        let cpu = run(&[Sec, Clc, Halt]);
        assert!(!cpu.carry, "wrong carry flag after `clc`");
    }

    #[test]
    fn cmp_sets_zero_flag_if_operand_equal() {
        for reg in REGISTERS {
            // The other registers stay 0, so comparing the wrong one fails.
            let cpu = run(&[Ld(reg, 100), Cmp(reg, 100), Halt]);
            assert!(cpu.zero, "wrong ZERO flag after `cmp {reg}, 100`");
        }
    }

    #[test]
    fn cmp_clears_zero_flag_if_operand_not_equal() {
        for reg in REGISTERS {
            // `ld {reg}, 0` sets Z first, so this fails if `cmp` never clears it.
            let cpu = run(&[Ld(reg, 0), Cmp(reg, 1), Halt]);
            assert!(!cpu.zero, "wrong ZERO flag after `cmp {reg}, 1`");
        }
    }

    #[test]
    fn cmp_leaves_register_unchanged() {
        for reg in REGISTERS {
            let cpu = run(&[Ld(reg, 7), Cmp(reg, 1), Halt]);
            assert_eq!(cpu.get_register(reg), 7, "`cmp {reg}` changed {reg:?}");
        }
    }

    #[test]
    fn cmp_updates_carry_flag() {
        for reg in REGISTERS {
            let cpu = run(&[Ld(reg, 1), Cmp(reg, 0), Halt]);
            assert!(cpu.carry, "carry not set after `cmp {reg}, 0`");

            let cpu = run(&[Ld(reg, 1), Cmp(reg, 1), Halt]);
            assert!(cpu.carry, "carry not set after `cmp {reg}, 1`");

            // Carry starts clear, so `sec` first: without it, a `cmp` that
            // never cleared carry would still pass.
            let cpu = run(&[Sec, Ld(reg, 0), Cmp(reg, 1), Halt]);
            assert!(!cpu.carry, "carry not cleared after `cmp {reg}, 1`");
        }
    }

    #[test]
    fn and_keeps_bits_set_in_both() {
        for reg in REGISTERS {
            let cpu = run(&[Ld(reg, 0b1100), And(reg, 0b1010), Halt]);
            assert_eq!(cpu.get_register(reg), 0b1000, "wrong {reg:?}");
            assert!(!cpu.zero, "zero flag not cleared");

            // No bits in common: the result is 0, so Z is set.
            let cpu = run(&[Ld(reg, 0b1100), And(reg, 0b0011), Halt]);
            assert_eq!(cpu.get_register(reg), 0, "wrong {reg:?}");
            assert!(cpu.zero, "zero flag not set");
        }
    }

    #[test]
    fn and_leaves_carry_flag_unchanged() {
        for reg in REGISTERS {
            let cpu = run(&[Sec, Ld(reg, 1), And(reg, 1), Halt]);
            assert!(cpu.carry, "carry changed by `and {reg}, 1`");

            let cpu = run(&[Clc, Ld(reg, 1), And(reg, 1), Halt]);
            assert!(!cpu.carry, "carry changed by `and {reg}, 1`");
        }
    }

    #[test]
    fn zero_flag_is_set_if_register_is_zero() {
        for reg in REGISTERS {
            let cpu = run(&[Inc(reg), Dec(reg), Halt]);
            assert!(cpu.zero, "wrong ZERO flag after `dec {reg}` to 0");
        }
    }

    #[test]
    fn register_instructions_leave_other_registers_alone() {
        for reg in REGISTERS {
            let cpu = run(&[
                Ld(reg, 5),
                Inc(reg),
                Dec(reg),
                Add(reg, 1),
                Sub(reg, 1),
                Cmp(reg, 0),
                Halt,
            ]);
            for other in REGISTERS {
                if other != reg {
                    assert_eq!(
                        cpu.get_register(other),
                        0,
                        "instructions on {reg:?} changed {other:?}"
                    );
                }
            }
        }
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
    fn beq_does_not_take_branch_if_zero_flag_clear() {
        let cpu = run(&[Ld(Reg::A, 1), Beq(1), Halt, Halt]);
        assert_eq!(cpu.pc, PROGRAM_START + 5, "wrong PC");
    }

    #[test]
    fn beq_takes_branch_if_zero_flag_set() {
        let cpu = run(&[Ld(Reg::A, 0), Beq(1), Halt, Halt]);
        assert_eq!(cpu.pc, PROGRAM_START + 6, "wrong PC");
    }

    #[test]
    fn bne_does_not_take_branch_if_zero_flag_set() {
        let cpu = run(&[Ld(Reg::A, 0), Bne(1), Halt, Halt]);
        assert_eq!(cpu.pc, PROGRAM_START + 5, "wrong PC");
    }

    #[test]
    fn bne_takes_branch_if_zero_flag_clear() {
        let cpu = run(&[Ld(Reg::A, 1), Bne(1), Halt, Halt]);
        assert_eq!(cpu.pc, PROGRAM_START + 6, "wrong PC");
    }

    #[test]
    fn bcs_does_not_take_branch_if_carry_flag_clear() {
        let cpu = run(&[Clc, Bcs(1), Halt, Halt]);
        assert_eq!(cpu.pc, PROGRAM_START + 4, "wrong PC");
    }

    #[test]
    fn bcs_takes_branch_if_carry_flag_set() {
        let cpu = run(&[Sec, Bcs(1), Halt, Halt]);
        assert_eq!(cpu.pc, PROGRAM_START + 5, "wrong PC");
    }

    #[test]
    fn bcc_does_not_take_branch_if_carry_flag_set() {
        let cpu = run(&[Sec, Bcc(1), Halt, Halt]);
        assert_eq!(cpu.pc, PROGRAM_START + 4, "wrong PC");
    }

    #[test]
    fn bcc_takes_branch_if_carry_flag_clear() {
        let cpu = run(&[Clc, Bcc(1), Halt, Halt]);
        assert_eq!(cpu.pc, PROGRAM_START + 5, "wrong PC");
    }

    #[test]
    fn negative_displacement_branches_backward() {
        // Counts B down from 3. `bne -3` sits at 259-260, so PC is 261 when
        // it branches, and 261 - 3 lands back on `dec b` at 258.
        let cpu = run(&[Ld(Reg::B, 3), Dec(Reg::B), Bne(-3), Halt]);
        assert_eq!(cpu.b, 0, "loop stopped before B reached 0");
        assert_eq!(cpu.pc, PROGRAM_START + 6, "wrong PC after the loop");
    }

    #[test]
    fn branch_wraps_around_below_address_0() {
        // `bra -3` at 0-1 leaves PC at 2, and 2 - 3 wraps to 65_535.
        let mut cpu = Cpu::default();
        cpu.mem.load(0, &assemble(&[Bra(-3)])).unwrap();
        cpu.step().unwrap();
        assert_eq!(cpu.pc, 65_535, "wrong PC after branching below 0");
    }
}
