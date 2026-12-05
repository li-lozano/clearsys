use std::path::Path;

use anyhow::Result;

use crate::core::distro::{self, Distro};
use crate::core::executor;

#[derive(Debug, Clone)]
pub struct Context {
    pub dry_run: bool,
    pub assume_yes: bool,
    pub distro: Distro,
    pub is_root: bool,
    pub use_pkexec: bool,
}

impl Context {
    pub fn detect(dry_run: bool, assume_yes: bool) -> Self {
        Self {
            dry_run,
            assume_yes,
            distro: distro::detect(),
            is_root: is_root(),
            use_pkexec: false,
        }
    }

    pub fn with_pkexec(mut self) -> Self {
        self.use_pkexec = true;
        self
    }

    pub fn run(&self, program: &str, args: &[&str]) -> Result<()> {
        executor::run(self.dry_run, program, args)
    }

    pub fn run_elevated(&self, program: &str, args: &[&str]) -> Result<()> {
        if self.is_root {
            return self.run(program, args);
        }

        if self.use_pkexec && Path::new("/usr/bin/pkexec").exists() {
            let program = resolve_program(program);
            let mut elevated = Vec::with_capacity(args.len() + 1);
            elevated.push(program);
            elevated.extend(args.iter().map(|argument| argument.to_string()));
            let refs: Vec<&str> = elevated.iter().map(String::as_str).collect();
            return executor::run(self.dry_run, "pkexec", &refs);
        }

        let mut elevated = Vec::with_capacity(args.len() + 1);
        elevated.push(program);
        elevated.extend_from_slice(args);
        executor::run(self.dry_run, "sudo", &elevated)
    }

    pub fn capture(&self, program: &str, args: &[&str]) -> Result<String> {
        executor::capture(program, args)
    }
}

fn resolve_program(program: &str) -> String {
    if program.starts_with('/') {
        return program.to_string();
    }

    for directory in ["/usr/bin", "/bin", "/usr/sbin", "/sbin", "/usr/local/bin"] {
        let candidate = format!("{directory}/{program}");
        if Path::new(&candidate).exists() {
            return candidate;
        }
    }

    program.to_string()
}

fn is_root() -> bool {
    // SAFETY: geteuid has no preconditions and never fails.
    unsafe { libc::geteuid() == 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_known_programs_to_absolute_paths() {
        assert!(resolve_program("apt-get").starts_with('/'));
        assert_eq!(resolve_program("/custom/program"), "/custom/program");
    }
}
