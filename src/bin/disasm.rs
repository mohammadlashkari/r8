use anyhow::{Context, Result, bail};
use r8::cpu;
use r8::instruction;
use std::env;
use std::fs;

fn main() -> Result<()> {
    let Some(path) = env::args().nth(1) else {
        bail!("usage: disasm <file>");
    };
    let program = fs::read(&path).with_context(|| format!("can't read {path}"))?;
    print!("{}", instruction::disassemble(&program, cpu::PROGRAM_START));
    Ok(())
}
