use std::collections::HashSet;

use anyhow::Result;

use crate::cleaners::{CleanOutcome, Cleaner, ScanReport, details_with_limit};
use crate::core::{Context, format};

const MAX_EXTENSION_DEPTH: u8 = 3;
const DETAIL_LIMIT: usize = 200;

pub struct FlatpakUnusedCleaner;

#[derive(Debug, Clone)]
struct Runtime {
    reference: String,
    bytes: u64,
    installation: String,
}

impl Cleaner for FlatpakUnusedCleaner {
    fn id(&self) -> &'static str {
        "flatpak"
    }

    fn title(&self) -> &'static str {
        "Unused Flatpak runtimes"
    }

    fn scan(&self, ctx: &Context) -> Result<ScanReport> {
        let unused = unused_runtimes(ctx)?;
        let details = details_with_limit(
            unused.iter().map(|runtime| {
                format!(
                    "{} [{}] ({})",
                    runtime.reference,
                    runtime.installation,
                    format::bytes(runtime.bytes)
                )
            }),
            DETAIL_LIMIT,
        );

        Ok(ScanReport {
            bytes: unused.iter().map(|runtime| runtime.bytes).sum(),
            items: unused.len(),
            note: Some("flatpak decides the final set on apply".to_string()),
            details,
        })
    }

    fn clean(&self, ctx: &Context) -> Result<CleanOutcome> {
        let unused = unused_runtimes(ctx)?;
        let mut outcome = CleanOutcome {
            bytes: unused.iter().map(|runtime| runtime.bytes).sum(),
            removed: unused.len(),
            failed: 0,
        };

        if ctx.dry_run || unused.is_empty() {
            return Ok(outcome);
        }

        let mut installations: Vec<String> = unused
            .iter()
            .map(|runtime| runtime.installation.clone())
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();
        installations.sort();

        for installation in installations {
            let mut args = vec![
                "uninstall".to_string(),
                "--unused".to_string(),
                "--assumeyes".to_string(),
                "--noninteractive".to_string(),
            ];

            if installation == "user" {
                args.push("--user".to_string());
            } else if !installation.is_empty() && installation != "system" {
                args.push(format!("--installation={installation}"));
            }

            let refs: Vec<&str> = args.iter().map(String::as_str).collect();
            let result = if installation == "user" {
                ctx.run("flatpak", &refs)
            } else {
                ctx.run_elevated("flatpak", &refs)
            };

            if let Err(error) = result {
                eprintln!("  warning: flatpak ({installation}): {error}");
                outcome.failed += 1;
            }
        }

        Ok(outcome)
    }
}

fn unused_runtimes(ctx: &Context) -> Result<Vec<Runtime>> {
    let runtimes = installed_runtimes(ctx)?;
    let used = used_references(ctx)?;

    Ok(runtimes
        .into_iter()
        .filter(|runtime| !used.contains(&runtime.reference))
        .collect())
}

fn installed_runtimes(ctx: &Context) -> Result<Vec<Runtime>> {
    let output = ctx.capture(
        "flatpak",
        &["list", "--runtime", "--columns=ref,size,installation"],
    )?;
    Ok(parse_runtimes(&output))
}

fn used_references(ctx: &Context) -> Result<HashSet<String>> {
    let mut used = HashSet::new();
    let output = ctx.capture("flatpak", &["list", "--app", "--columns=ref,installation"])?;

    for (reference, installation) in parse_apps(&output) {
        collect_extensions(ctx, &reference, &installation, &mut used, 0);

        if let Some(runtime) = show_runtime(ctx, &reference, &installation) {
            collect_extensions(ctx, &runtime, &installation, &mut used, 0);
        }
    }

    Ok(used)
}

fn show_runtime(ctx: &Context, reference: &str, installation: &str) -> Option<String> {
    let args = info_args(installation, &["--show-runtime", reference]);
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let output = ctx.capture("flatpak", &refs).ok()?;
    let reference = normalize_ref(&output);

    (!reference.is_empty()).then_some(reference)
}

fn collect_extensions(
    ctx: &Context,
    reference: &str,
    installation: &str,
    used: &mut HashSet<String>,
    depth: u8,
) {
    if depth > MAX_EXTENSION_DEPTH || !used.insert(reference.to_string()) {
        return;
    }

    let args = info_args(installation, &["--show-extensions", reference]);
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let Ok(output) = ctx.capture("flatpak", &refs) else {
        return;
    };

    for extension in parse_extensions(&output) {
        collect_extensions(ctx, &extension, installation, used, depth + 1);
    }
}

fn info_args(installation: &str, rest: &[&str]) -> Vec<String> {
    let mut args = vec!["info".to_string()];

    match installation {
        "user" => args.push("--user".to_string()),
        "system" | "" => args.push("--system".to_string()),
        other => args.push(format!("--installation={other}")),
    }

    args.extend(rest.iter().map(|argument| argument.to_string()));
    args
}

fn parse_runtimes(output: &str) -> Vec<Runtime> {
    output
        .lines()
        .filter_map(|line| {
            let mut parts = line.splitn(3, '\t');
            let reference = normalize_ref(parts.next()?);
            if reference.is_empty() || reference.eq_ignore_ascii_case("ref") {
                return None;
            }
            let bytes = parts.next().and_then(format::parse_size).unwrap_or(0);
            let installation = parts.next().unwrap_or("system").trim().to_string();

            Some(Runtime {
                reference,
                bytes,
                installation,
            })
        })
        .collect()
}

fn parse_apps(output: &str) -> Vec<(String, String)> {
    output
        .lines()
        .filter_map(|line| {
            let mut parts = line.splitn(2, '\t');
            let reference = normalize_ref(parts.next()?);
            if reference.is_empty() || reference.eq_ignore_ascii_case("ref") {
                return None;
            }
            let installation = parts.next().unwrap_or("system").trim().to_string();

            Some((reference, installation))
        })
        .collect()
}

fn parse_extensions(output: &str) -> Vec<String> {
    output
        .lines()
        .filter_map(|line| {
            let rest = line.trim().strip_prefix("Extension:")?;
            let reference = normalize_ref(rest);
            (!reference.is_empty()).then_some(reference)
        })
        .collect()
}

fn normalize_ref(raw: &str) -> String {
    let raw = raw.trim();
    let raw = raw
        .strip_prefix("runtime/")
        .or_else(|| raw.strip_prefix("app/"))
        .unwrap_or(raw);

    raw.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_runtimes_with_size() {
        let output = "org.freedesktop.Platform/x86_64/24.08\t691.3\u{a0}MB\tsystem\nio.elementary.Platform/x86_64/7.2\t897.7\u{a0}MB\tuser\n";
        let runtimes = parse_runtimes(output);
        assert_eq!(runtimes.len(), 2);
        assert_eq!(
            runtimes[0].reference,
            "org.freedesktop.Platform/x86_64/24.08"
        );
        assert_eq!(runtimes[0].installation, "system");
        assert_eq!(runtimes[1].installation, "user");
        assert_eq!(runtimes[1].bytes, 897 * 1024 * 1024 + 734_003);
    }

    #[test]
    fn parses_app_references() {
        let output = "com.discordapp.Discord/x86_64/stable\tsystem\n";
        let apps = parse_apps(output);
        assert_eq!(
            apps,
            vec![(
                "com.discordapp.Discord/x86_64/stable".into(),
                "system".into()
            )]
        );
    }

    #[test]
    fn parses_extensions_and_strips_prefix() {
        let output = "     Extension: runtime/org.freedesktop.Platform.GL.default/x86_64/26.08\n     Extension: runtime/org.freedesktop.Platform.Locale/x86_64/26.08\n";
        let extensions = parse_extensions(output);
        assert_eq!(extensions.len(), 2);
        assert_eq!(
            extensions[0],
            "org.freedesktop.Platform.GL.default/x86_64/26.08"
        );
    }
}
