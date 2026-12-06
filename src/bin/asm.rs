use anyhow::{Context, Result, bail};
use r8::instruction;
use std::env;
use std::fs;
use std::io::{self, IsTerminal, Write};
use std::path::PathBuf;

/// Assembles a `.asm` file, or source piped to stdin, and writes the machine
/// code to stdout.
fn main() -> Result<()> {
    // Raw bytes would garble the terminal.
    if io::stdout().is_terminal() {
        bail!("output is binary: redirect it to a file, as in `asm hi.asm > hi.bin`");
    }

    let source = match env::args().nth(1).map(PathBuf::from) {
        Some(path) => {
            if path.extension().is_none_or(|ext| ext != "asm") {
                bail!("expected a .asm file");
            }
            fs::read_to_string(&path).with_context(|| format!("can't read {}", path.display()))?
        }
        None if io::stdin().is_terminal() => bail!("usage: asm <file>, or pipe source to stdin"),
        None => io::read_to_string(io::stdin())?,
    };

    let program = instruction::parse_program(&source)?;
    let code = instruction::assemble(&program);
    io::stdout().write_all(&code)?;

    Ok(())
}
