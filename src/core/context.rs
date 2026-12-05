use anyhow::Result;

use crate::core::distro::{self, Distro};
use crate::core::executor;

#[derive(Debug, Clone)]
pub struct Context {
    pub dry_run: bool,
    pub assume_yes: bool,
    pub distro: Distro,
    pub is_root: bool,
}

impl Context {
    pub fn detect(dry_run: bool, assume_yes: bool) -> Self {
        Self {
            dry_run,
            assume_yes,
            distro: distro::detect(),
            is_root: is_root(),
        }
    }

    pub fn run(&self, program: &str, args: &[&str]) -> Result<()> {
        executor::run(self.dry_run, program, args)
    }

    pub fn run_elevated(&self, program: &str, args: &[&str]) -> Result<()> {
        if self.is_root {
            self.run(program, args)
        } else {
            let mut elevated = Vec::with_capacity(args.len() + 1);
            elevated.push(program);
            elevated.extend_from_slice(args);
            executor::run(self.dry_run, "sudo", &elevated)
        }
    }

    pub fn capture(&self, program: &str, args: &[&str]) -> Result<String> {
        executor::capture(program, args)
    }
}

fn is_root() -> bool {
    // SAFETY: geteuid has no preconditions and never fails.
    unsafe { libc::geteuid() == 0 }
}
