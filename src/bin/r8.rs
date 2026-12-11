use anyhow::{Context, Result, bail};
use r8::cpu::Cpu;
use r8::instruction::Instruction;
use std::env;
use std::fs;
use std::io::{self, IsTerminal, Read, Write};
use std::path::Path;

/// Runs a program until `halt`. With `--monitor`, steps through it instead.
fn main() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    // As `&str`s, so the match below can compare them with literals.
    let args: Vec<&str> = args.iter().map(String::as_str).collect();

    let mut cpu = Cpu::default();
    match args.as_slice() {
        ["--monitor", path] => {
            cpu.load_program(&read_program(path)?)?;
            monitor(&mut cpu)
        }
        [path] if !path.starts_with('-') => cpu.run_program(&read_program(path)?),
        // The monitor reads its commands from stdin, so only a plain run can
        // take the program from there.
        [] if !io::stdin().is_terminal() => {
            let mut program = Vec::new();
            io::stdin().read_to_end(&mut program)?;
            cpu.run_program(&program)
        }
        _ => bail!("usage: r8 [--monitor] <file>, or pipe machine code to stdin"),
    }
}

fn read_program(path: &str) -> Result<Vec<u8>> {
    if Path::new(path).extension().is_none_or(|ext| ext != "bin") {
        bail!("expected a .bin file");
    }
    fs::read(path).with_context(|| format!("can't read {path}"))
}

/// Shows the CPU state and the next instruction, then waits for a command:
/// `g` runs to the end, anything else runs one instruction.
fn monitor(cpu: &mut Cpu) -> Result<()> {
    println!("   PC   A   B ZC | NEXT");
    let mut buf = String::new();
    loop {
        let next = match Instruction::decode(&mut cpu.mem.reader(cpu.pc)) {
            Ok(instruction) => instruction.to_string(),
            Err(_) => format!("??? {}", cpu.mem.read(cpu.pc)),
        };
        print!(
            "{:05} {:03} {:03} {}{} | {} >",
            cpu.pc,
            cpu.a,
            cpu.b,
            u8::from(cpu.zero),
            u8::from(cpu.carry),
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
