//! The README's Five minutes and Commands sections, run line by line through `sh` with the real
//! binary on `PATH`, the way a reader pastes them. Both sections drifted from the binary once;
//! this is what stops that. The bakery block's clone is left out: it needs the network.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

struct Dir(PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn empty_dir(name: &str) -> Dir {
    let path = std::env::temp_dir().join(format!("trail-readme-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    Dir(path)
}

fn readme() -> String {
    std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/README.md")).unwrap()
}

/// The text under `## <heading>`, up to the next `## `.
fn section(text: &str, heading: &str) -> String {
    let start = text
        .find(&format!("\n## {heading}\n"))
        .unwrap_or_else(|| panic!("no section {heading}"))
        + 1;
    let rest = &text[start + 3..];
    let end = rest.find("\n## ").unwrap_or(rest.len());
    rest[..end].to_string()
}

/// The lines of a section's first fenced block.
fn first_block(section: &str) -> Vec<String> {
    section
        .split("```")
        .nth(1)
        .expect("a fenced block")
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(str::to_string)
        .collect()
}

/// The second cell of each table row, without its backticks and with `\|` as the reader sees it.
fn table_commands(section: &str) -> Vec<String> {
    section
        .lines()
        .filter(|l| l.starts_with("| `"))
        .map(|l| {
            let cell = l.split("` | `").nth(1).expect("two cells");
            cell.trim_end_matches("` |").replace("\\|", "|")
        })
        .collect()
}

fn sh(dir: &Path, line: &str) -> Output {
    let bin = Path::new(env!("CARGO_BIN_EXE_trailmark")).parent().unwrap();
    let path = format!(
        "{}:{}",
        bin.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    Command::new("sh")
        .args(["-c", line])
        .current_dir(dir)
        .env("PATH", path)
        .env_remove("TRAIL_ROOT")
        .env_remove("TRAIL_ADAPTERS")
        .output()
        .expect("sh runs")
}

fn run_all(dir: &Path, lines: &[String]) {
    for line in lines {
        let out = sh(dir, line);
        assert!(
            out.status.success(),
            "{line}\nexit {:?}\nstdout:\n{}\nstderr:\n{}",
            out.status.code(),
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

#[test]
fn five_minutes_runs_as_written_and_ends_clean() {
    let dir = empty_dir("five");
    let text = readme();
    let five = section(&text, "Five minutes");
    run_all(&dir.0, &first_block(&five));
    let out = sh(&dir.0, "trailmark check");
    let summary = "0 errors, 0 warnings, 2 records, 1 code references";
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        summary,
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(five.contains(summary), "the README prints the same line");
}

#[test]
fn the_commands_table_runs_in_order_from_five_minutes() {
    let dir = empty_dir("table");
    let text = readme();
    run_all(&dir.0, &first_block(&section(&text, "Five minutes")));
    let commands = section(&text, "Commands");
    run_all(&dir.0, &first_block(&commands));
    let mut rows = table_commands(&commands);
    assert!(rows.len() >= 18, "{rows:?}");
    // Five minutes ran it, and a second `init` is refused on purpose.
    assert_eq!(rows.remove(0), "trailmark init");
    for name in ["close", "figure", "why", "set", "terms"] {
        let prefix = format!("trailmark {name} ");
        assert!(
            rows.iter()
                .any(|r| r.starts_with(&prefix) || r == prefix.trim_end()),
            "no row for {name}: {rows:?}"
        );
    }
    run_all(&dir.0, &rows);
}

/// The README says what the bakery shows, so it has to be true of the bakery.
#[test]
fn the_bakery_block_runs_and_shows_the_approach() {
    let bakery = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/bakery"));
    let text = readme();
    let five = section(&text, "Five minutes");
    let block = five
        .split("```")
        .find(|b| b.contains("git clone"))
        .expect("the bakery block");
    let lines: Vec<String> = block
        .lines()
        .filter(|l| l.starts_with("trailmark "))
        .map(str::to_string)
        .collect();
    assert!(lines.iter().any(|l| l.starts_with("trailmark why ")));
    run_all(bakery, &lines);

    let why = sh(bakery, "trailmark why kitchen/rack.ts:5");
    assert!(String::from_utf8_lossy(&why.stdout).contains("RULE-12 → Gluten-free"));
    let test = sh(bakery, "trailmark why tests/rack.test.ts");
    assert!(String::from_utf8_lossy(&test.stdout).contains("RULE-12"));
    let check = sh(bakery, "trailmark check");
    let printed = String::from_utf8_lossy(&check.stdout);
    assert!(!printed.contains("C24"), "no uncited rule: {printed}");
    assert!(!printed.contains("C23"), "{printed}");
}

/// "`trailmark` finds `trail.toml` by walking up from the working directory."
#[test]
fn commands_work_from_a_subdirectory() {
    let dir = empty_dir("subdirectory");
    let bin = env!("CARGO_BIN_EXE_trailmark");
    let run = |cwd: &Path, line: &str| {
        let out = Command::new("sh")
            .args(["-c", &format!("\"{bin}\" {line}")])
            .env_remove("TRAIL_ROOT")
            .current_dir(cwd)
            .output()
            .unwrap();
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    };
    assert_eq!(run(&dir.0, "init").0, Some(0));
    assert_eq!(
        run(&dir.0, "add loop P1 --title x --item none --platform docs").0,
        Some(0)
    );
    let sub = dir.0.join("src/api");
    std::fs::create_dir_all(&sub).unwrap();
    std::fs::write(sub.join("incident.md"), "It broke.\n").unwrap();
    std::fs::write(sub.join("rule.md"), "Keep it whole.\n").unwrap();
    std::fs::write(sub.join("a.py"), "# RULE-1: whole\n").unwrap();

    let (code, out, err) = run(
        &sub,
        "add rule --for P1 --title Whole --areas app --part incident=incident.md --part rule=rule.md",
    );
    assert_eq!(code, Some(0), "{out}{err}");
    let (code, out, err) = run(&sub, "check");
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(out.contains("1 code references"), "{out}");
    for target in ["a.py:1", "src/api/a.py:1"] {
        let (code, out, err) = run(&sub, &format!("why {target}"));
        assert_eq!(code, Some(0), "{target}: {out}{err}");
        assert!(out.starts_with("src/api/a.py:1  cites RULE-1"), "{out}");
    }
}

/// C24 stops at five ids, and the README says how to compose the whole list.
#[test]
fn the_full_uncited_list_composes_as_the_readme_says() {
    let dir = empty_dir("uncited");
    let five = section(&readme(), "Five minutes");
    let block = five
        .split("```")
        .find(|b| b.contains("comm -23"))
        .expect("the composed list");
    let lines: Vec<String> = first_block(&five)
        .into_iter()
        .filter(|l| !l.contains("adapter install"))
        .collect();
    run_all(&dir.0, &lines);
    std::fs::write(dir.0.join("rule.md"), "Trays carry a code.\n").unwrap();
    run_all(
        &dir.0,
        &["trailmark add rule --for P1 --title \"Trays carry codes\" --areas app --part incident=incident.md --part rule=rule.md".to_string()],
    );
    let script: Vec<&str> = block.lines().filter(|l| !l.trim().is_empty()).collect();
    let out = sh(&dir.0, &script.join("\n"));
    assert_eq!(String::from_utf8_lossy(&out.stdout), "RULE-2\n");
}
