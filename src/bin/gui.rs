use anyhow::{Context, Result};
use std::path::PathBuf;

fn main() -> Result<()> {
    let path = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .context("Usage: square-gui <image>")?;

    let _ = square::gui::run_interactive_crop(&path, false, true)?;

    Ok(())
}
