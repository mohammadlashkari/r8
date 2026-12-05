use anyhow::{Context, Result, bail};
use std::env;
use std::fs;

fn main() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some((path, values)) = args.split_first() else {
        bail!("usage: makebin <file> <byte>...");
    };
    let bytes = values
        .iter()
        .map(|v| {
            v.parse::<u8>()
                .with_context(|| format!("invalid byte {v:?}"))
        })
        .collect::<Result<Vec<u8>>>()?;

    fs::write(path, bytes).with_context(|| format!("can't write {path}"))?;

    Ok(())
}
