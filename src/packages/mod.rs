pub mod apt;
pub mod flatpak;
pub mod snap;

use anyhow::{Result, bail};

use crate::core::Context;

#[derive(Debug, Clone)]
pub struct Package {
    pub name: String,
    pub version: String,
    pub description: Option<String>,
    pub manager: &'static str,
}

pub trait PackageManager: Send + Sync {
    fn id(&self) -> &'static str;
    fn is_available(&self, ctx: &Context) -> bool;
    fn list(&self, ctx: &Context) -> Result<Vec<Package>>;
    fn uninstall(&self, ctx: &Context, package: &str, purge: bool) -> Result<()>;

    fn version(&self, _ctx: &Context) -> Option<String> {
        None
    }
}

pub fn all() -> Vec<Box<dyn PackageManager>> {
    vec![
        Box::new(apt::Apt),
        Box::new(snap::Snap),
        Box::new(flatpak::Flatpak),
    ]
}

pub fn available(ctx: &Context) -> Vec<Box<dyn PackageManager>> {
    all()
        .into_iter()
        .filter(|manager| manager.is_available(ctx))
        .collect()
}

pub fn find(ctx: &Context, id: &str) -> Option<Box<dyn PackageManager>> {
    all()
        .into_iter()
        .find(|manager| manager.id() == id && manager.is_available(ctx))
}

pub fn validate_name(name: &str) -> Result<()> {
    if name.is_empty() {
        bail!("empty package name");
    }
    if name.starts_with('-') {
        bail!("invalid package name: {name}");
    }
    if !name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '+' | '-' | ':'))
    {
        bail!("invalid package name: {name}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_normal_names() {
        assert!(validate_name("firefox").is_ok());
        assert!(validate_name("org.gnome.Builder").is_ok());
        assert!(validate_name("libc6-dev").is_ok());
    }

    #[test]
    fn rejects_option_injection() {
        assert!(validate_name("--force-yes").is_err());
        assert!(validate_name("foo;rm -rf /").is_err());
    }
}
