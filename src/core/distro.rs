use std::fs;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Base {
    Ubuntu,
    Elementary,
    Debian,
    Unknown,
}

#[derive(Debug, Clone)]
pub struct Distro {
    pub id: String,
    pub name: String,
    pub version: String,
    pub id_like: String,
    pub base: Base,
}

impl Default for Distro {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            version: String::new(),
            id_like: String::new(),
            base: Base::Unknown,
        }
    }
}

pub fn detect() -> Distro {
    let raw = fs::read_to_string("/etc/os-release").unwrap_or_default();
    parse_os_release(&raw)
}

fn parse_os_release(raw: &str) -> Distro {
    let mut distro = Distro::default();

    for line in raw.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim().trim_matches('"').to_string();
        match key.trim() {
            "ID" => distro.id = value,
            "NAME" => distro.name = value,
            "VERSION_ID" => distro.version = value,
            "ID_LIKE" => distro.id_like = value,
            _ => {}
        }
    }

    distro.base = detect_base(&distro.id, &distro.id_like);
    distro
}

fn detect_base(id: &str, id_like: &str) -> Base {
    if id.eq_ignore_ascii_case("elementary") {
        Base::Elementary
    } else if id.eq_ignore_ascii_case("ubuntu") || id_like.contains("ubuntu") {
        Base::Ubuntu
    } else if id.eq_ignore_ascii_case("debian") || id_like.contains("debian") {
        Base::Debian
    } else {
        Base::Unknown
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_elementary_os_release() {
        let raw = r#"
NAME="elementary OS"
VERSION="8.1"
ID=elementary
ID_LIKE="ubuntu debian"
VERSION_ID="8"
"#;
        let distro = parse_os_release(raw);
        assert_eq!(distro.id, "elementary");
        assert_eq!(distro.version, "8");
        assert_eq!(distro.base, Base::Elementary);
    }

    #[test]
    fn parses_ubuntu_os_release() {
        let raw = r#"
NAME="Ubuntu"
VERSION_ID="24.04"
ID=ubuntu
ID_LIKE=debian
"#;
        let distro = parse_os_release(raw);
        assert_eq!(distro.base, Base::Ubuntu);
    }
}
