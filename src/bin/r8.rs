use anyhow::{Context, Result, bail};
use r8::Cpu;
use std::env;
use std::fs;

fn main() -> Result<()> {
    let Some(path) = env::args().nth(1) else {
        bail!("usage: r8 <file>");
    };
    let program = fs::read(&path).with_context(|| format!("can't read {path}"))?;
    let mut cpu = Cpu::default();
    cpu.monitor_program(&program)?;

    Ok(())
}
