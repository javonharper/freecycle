use std::path::PathBuf;

use anyhow::{Context, Result};

use crate::ride::types::Ride;

pub fn parse(path: PathBuf) -> Result<Ride> {
    let content = std::fs::read_to_string(path).context("Failed to read ride file")?;

    let result: Ride = toml::from_str(&content).context("Failed to parse ride file")?;

    Ok(result)
}
