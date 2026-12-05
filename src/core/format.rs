use humansize::{BINARY, format_size};

pub fn bytes(value: u64) -> String {
    format_size(value, BINARY)
}

pub fn parse_size(raw: &str) -> Option<u64> {
    let text = raw.trim().replace(',', "");
    let split_at = text
        .find(|c: char| !c.is_ascii_digit() && c != '.')
        .unwrap_or(text.len());
    let (number, suffix) = text.split_at(split_at);
    let number: f64 = number.parse().ok()?;

    let unit: String = suffix
        .trim()
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .collect::<String>()
        .to_ascii_uppercase();
    let multiplier: f64 = match unit.as_str() {
        "" | "B" => 1.0,
        "K" | "KB" | "KIB" => 1024.0,
        "M" | "MB" | "MIB" => 1024.0 * 1024.0,
        "G" | "GB" | "GIB" => 1024.0 * 1024.0 * 1024.0,
        "T" | "TB" | "TIB" => 1024.0 * 1024.0 * 1024.0 * 1024.0,
        _ => return None,
    };

    Some((number * multiplier) as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_human_sizes() {
        assert_eq!(parse_size("512B"), Some(512));
        assert_eq!(parse_size("1.5K"), Some(1536));
        assert_eq!(parse_size("2 GiB"), Some(2 * 1024 * 1024 * 1024));
    }

    #[test]
    fn parses_thousands_separator() {
        assert_eq!(parse_size("1,234kB"), Some(1_234 * 1024));
    }

    #[test]
    fn rejects_unknown_units() {
        assert_eq!(parse_size("10 light years"), None);
    }
}
