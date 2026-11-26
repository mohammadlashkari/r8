use r8::Cpu;
use std::io;

fn main() -> io::Result<()> {
    let mut cpu = Cpu::default();
    cpu.monitor()?;

    Ok(())
}
