use anyhow::{Context, Result, bail};
use r8::Cpu;
use std::env;
use std::fs;

fn main() -> Result<()> {
    // let Some(path) = env::args().nth(1) else {
    //     bail!("usage: r8 <file>");
    // };
    // let program = fs::read(&path).with_context(|| format!("can't read {path}"))?;
    let program = [r8::LD_A, 65, r8::TRAP, 32, r8::HALT];
    let mut cpu = Cpu::default();
    cpu.run_program(&program)?;

    Ok(())
}
