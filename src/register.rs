use anyhow::{Error, Result, bail};
use std::{fmt, str::FromStr};

/// CPU registers. Each value is the register's number in machine code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Reg {
    A = 0,
    B = 1,
}

/// Shows the register the way assembly writes it: `a` or `b`.
impl fmt::Display for Reg {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::A => write!(f, "a"),
            Self::B => write!(f, "b"),
        }
    }
}

/// A register's number, as it appears in the low nibble of its opcodes.
impl From<Reg> for u8 {
    fn from(reg: Reg) -> Self {
        reg as u8
    }
}

/// The register with this number: the reverse of `u8::from(reg)`.
impl TryFrom<u8> for Reg {
    type Error = Error;

    fn try_from(code: u8) -> Result<Self> {
        let reg = match code {
            0 => Self::A,
            1 => Self::B,
            _ => bail!("no register {code}"),
        };
        Ok(reg)
    }
}

/// Parses a register name the way `Display` shows it.
impl FromStr for Reg {
    type Err = Error;

    fn from_str(name: &str) -> Result<Self> {
        match name {
            "a" => Ok(Self::A),
            "b" => Ok(Self::B),
            _ => bail!("unknown register {name:?}"),
        }
    }
}
