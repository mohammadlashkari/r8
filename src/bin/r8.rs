use anyhow::Result;
use r8::Cpu;

fn main() -> Result<()> {
    let mut cpu = Cpu::default();
    cpu.monitor_program(&[r8::BRA, 1, r8::HALT, r8::HALT])?;

    Ok(())
}
