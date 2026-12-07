use anyhow::{Error, Result, bail};
use std::{fmt, str::FromStr};

/// CPU registers
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reg {
    A,
    B,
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
