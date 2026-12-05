use std::path::{Path, PathBuf};

use anyhow::{Result, bail};

const PROTECTED: [&str; 9] = [
    "/", "/home", "/root", "/etc", "/usr", "/var", "/boot", "/opt", "/proc",
];

pub fn ensure_safe(path: &Path) -> Result<()> {
    let path = normalize(path);

    if PROTECTED
        .iter()
        .any(|protected| path == Path::new(protected))
    {
        bail!("refusing to delete protected path: {}", path.display());
    }

    Ok(())
}

fn normalize(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_protected_paths() {
        assert!(ensure_safe(Path::new("/")).is_err());
        assert!(ensure_safe(Path::new("/etc")).is_err());
    }

    #[test]
    fn allows_regular_paths() {
        assert!(ensure_safe(Path::new("/tmp/clearsys-test")).is_ok());
    }
}
