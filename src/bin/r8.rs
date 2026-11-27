use anyhow::Result;
use r8::Cpu;

fn main() -> Result<()> {
    let mut cpu = Cpu::default();
    cpu.mem[0] = 48;
    cpu.mem[1] = 48;
    cpu.mem[2] = 48;
    cpu.monitor()?;

    Ok(())
}
