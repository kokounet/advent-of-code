//! Scaffolds a new `dayXX` crate. Run with `cargo day [N]`.

use std::{fs, path::Path, process::ExitCode};

const CARGO_TOML: &str = r#"[package]
name = "{name}"
version.workspace = true
authors.workspace = true
description.workspace = true
edition.workspace = true

[dependencies]
anyhow.workspace = true
common.workspace = true

[lints]
workspace = true
"#;

const MAIN_RS: &str = r#"use anyhow::Result;
use common::time;

const INPUT: &str = include_str!("../input.txt");

fn main() -> Result<()> {
    let parsed = time!(parse(INPUT)?);
    println!("{}", time!(part1(parsed)));
    println!("{}", time!(part2(parsed)));
    Ok(())
}

fn parse(input: &str) -> Result<&str> {
    Ok(input)
}

fn part1(input: &str) -> u64 {
    let _ = input;
    0
}

fn part2(input: &str) -> u64 {
    let _ = input;
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../example.txt");

    #[test]
    fn test_part1() {
        let parsed = parse(EXAMPLE).unwrap();
        assert_eq!(part1(parsed), 1);
    }

    #[test]
    fn test_part2() {
        let parsed = parse(EXAMPLE).unwrap();
        assert_eq!(part2(parsed), 1);
    }
}
"#;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    // xtask lives in <workspace>/xtask, so the workspace root is its parent.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();

    let day: u32 = match std::env::args().nth(1) {
        Some(arg) => arg
            .parse()
            .map_err(|_| format!("`{arg}` is not a day number"))?,
        None => (1..=25)
            .find(|d| !root.join(format!("day{d:02}")).exists())
            .ok_or("all 25 days already exist")?,
    };
    if !(1..=25).contains(&day) {
        return Err(format!("day must be between 1 and 25, got {day}"));
    }

    let name = format!("day{day:02}");
    let dir = root.join(&name);
    if dir.exists() {
        return Err(format!("{name} already exists"));
    }

    let write = |rel: &str, content: &str| {
        let path = dir.join(rel);
        fs::create_dir_all(path.parent().unwrap())
            .and_then(|_| fs::write(&path, content))
            .map_err(|e| format!("writing {}: {e}", path.display()))
    };
    write("Cargo.toml", &CARGO_TOML.replace("{name}", &name))?;
    write("src/main.rs", MAIN_RS)?;
    write("input.txt", "")?;
    write("example.txt", "")?;

    println!("created {name}  ->  cargo run -p {name}  |  cargo test -p {name}");
    Ok(())
}
