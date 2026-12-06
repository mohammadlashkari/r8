use anyhow::{Context, Result, bail};
use r8::cpu::Cpu;
use r8::instruction::Instruction;
use std::env;
use std::fs;
use std::io::{self, Write};

fn main() -> Result<()> {
    let Some(path) = env::args().nth(1) else {
        bail!("usage: r8 <file>");
    };
    let program = fs::read(&path).with_context(|| format!("can't read {path}"))?;
    let mut cpu = Cpu::default();
    cpu.load_program(&program)?;
    monitor(&mut cpu)
}

/// Shows the CPU state and the next instruction, then waits for a command:
/// `g` runs to the end, anything else runs one instruction.
fn monitor(cpu: &mut Cpu) -> Result<()> {
    println!("   PC   A   B Z | NEXT");
    let mut buf = String::new();
    loop {
        let next = match Instruction::decode(&mut cpu.mem.reader(cpu.pc)) {
            Ok(instruction) => instruction.to_string(),
            Err(_) => format!("??? {}", cpu.mem.read(cpu.pc)),
        };
        print!(
            "{:05} {:03} {:03} {} | {} >",
            cpu.pc,
            cpu.a,
            cpu.b,
            u8::from(cpu.zero),
            next,
        );
        io::stdout().flush()?;

        if io::stdin().read_line(&mut buf)? == 0 {
            break;
        }
        if buf.trim() == "g" {
            cpu.run()?;
        } else {
            cpu.step()?;
        }
        if cpu.halted {
            break;
        }
        buf.clear();
    }
    Ok(())
}
