use anyhow::Result;
use r8::{self, HALT};

fn main() -> Result<()> {
    let mut cpu = r8::Cpu::default();
    cpu.monitor_program(&[r8::INC_A, r8::DEC_A, HALT])?;

    Ok(())
}
