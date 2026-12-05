use std::io::{self, Write};

use anyhow::{Result, bail};

pub fn confirm(message: &str, assume_yes: bool) -> Result<()> {
    if assume_yes {
        return Ok(());
    }

    print!("{message} [y/N] ");
    io::stdout().flush()?;

    let mut answer = String::new();
    io::stdin().read_line(&mut answer)?;

    if matches!(answer.trim(), "y" | "Y" | "yes" | "YES" | "Yes") {
        Ok(())
    } else {
        bail!("cancelled")
    }
}
