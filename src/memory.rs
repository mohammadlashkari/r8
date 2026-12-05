use anyhow::{Context, Result};

const MEM_LEN: usize = u16::MAX as usize + 1;

/// The CPU's 64K address space. Every u16 is a valid address.
#[derive(Debug)]
pub struct Memory {
    bytes: [u8; MEM_LEN],
}

impl Default for Memory {
    fn default() -> Self {
        Self {
            bytes: [0; MEM_LEN],
        }
    }
}

impl Memory {
    pub fn read(&self, addr: u16) -> u8 {
        // Never out of bounds: MEM_LEN covers the whole u16 range.
        self.bytes[usize::from(addr)]
    }

    /// Fails if `program` runs past the end of memory: unlike `reader`, it
    /// doesn't wrap.
    pub fn load(&mut self, addr: u16, program: &[u8]) -> Result<()> {
        let start = usize::from(addr);
        self.bytes
            .get_mut(start..start + program.len())
            .context("program too long")?
            .copy_from_slice(program);
        Ok(())
    }

    /// Reads bytes one at a time from `addr`, the way the CPU fetches code.
    pub fn reader(&self, addr: u16) -> Reader<'_> {
        Reader { memory: self, addr }
    }
}

/// Never runs out: after the last address it wraps to 0, so only take as
/// many bytes as you need.
pub struct Reader<'a> {
    memory: &'a Memory,
    /// Where the next byte comes from.
    pub addr: u16,
}

impl Iterator for Reader<'_> {
    type Item = u8;

    fn next(&mut self) -> Option<u8> {
        let byte = self.memory.read(self.addr);
        self.addr = self.addr.wrapping_add(1);
        Some(byte)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_copies_program_to_address() {
        let mut memory = Memory::default();
        memory.load(65_534, &[1, 2]).unwrap();
        assert_eq!(memory.read(65_534), 1);
        assert_eq!(memory.read(65_535), 2);
    }

    #[test]
    fn load_rejects_program_past_end_of_memory() {
        let mut memory = Memory::default();
        let err = memory.load(65_535, &[1, 2]).unwrap_err();
        assert_eq!(err.to_string(), "program too long");
    }

    #[test]
    fn reader_wraps_from_end_of_memory_to_start() {
        let mut memory = Memory::default();
        memory.load(65_535, &[7]).unwrap();
        memory.load(0, &[8]).unwrap();
        let mut reader = memory.reader(65_535);
        assert_eq!(reader.next(), Some(7));
        assert_eq!(reader.next(), Some(8));
        assert_eq!(reader.addr, 1);
    }
}
