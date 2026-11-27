use anyhow::Result;
use r8::Cpu;

fn main() -> Result<()> {
    let mut cpu = Cpu::default();
    cpu.monitor_program(&[r8::INC_A, r8::JMP, 0, 0])?;

    Ok(())
}
