use anyhow::{Context, Result, bail};
use r8::cpu;
use r8::instruction;
use std::env;
use std::fs;
use std::io::{self, IsTerminal, Read};
use std::path::PathBuf;

/// Disassembles a `.bin` file, or machine code piped to stdin.
fn main() -> Result<()> {
    let program = match env::args().nth(1).map(PathBuf::from) {
        Some(path) => {
            if path.extension().is_none_or(|ext| ext != "bin") {
                bail!("expected a .bin file");
            }
            fs::read(&path).with_context(|| format!("can't read {}", path.display()))?
        }
        None if io::stdin().is_terminal() => {
            bail!("usage: disasm <file>, or pipe machine code to stdin")
        }
        None => {
            let mut program = Vec::new();
            io::stdin().read_to_end(&mut program)?;
            program
        }
    };

    print!("{}", instruction::disassemble(&program, cpu::PROGRAM_START));
    Ok(())
}
