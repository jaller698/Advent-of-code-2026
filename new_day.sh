#!/usr/bin/env bash
# Usage: ./new_day.sh <day>
# Creates dayNN/ crate in the workspace with input/example.txt and input/input.txt.
# If AOC_SESSION is set (your adventofcode.com session cookie), the real input is downloaded.
set -euo pipefail

YEAR=2026
if [[ $# -ne 1 || ! "$1" =~ ^[0-9]+$ ]]; then
    echo "Usage: $0 <day>" >&2
    exit 1
fi

DAY_NUM=$((10#$1))
DAY=$(printf "%02d" "$DAY_NUM")
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
DIR="$ROOT/day$DAY"

if [[ -e "$DIR" ]]; then
    echo "day$DAY already exists" >&2
    exit 1
fi

mkdir -p "$DIR/src" "$DIR/input"

cat > "$DIR/Cargo.toml" <<TOML
[package]
name = "day$DAY"
version = "0.1.0"
edition.workspace = true

[dependencies]
TOML

cat > "$DIR/src/main.rs" <<'RUST'
use std::path::PathBuf;

fn read_input(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("input").join(name);
    let input = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("could not read {}: {e}", path.display()));
    assert!(!input.trim().is_empty(), "{} is empty - paste the puzzle input into it", path.display());
    input
}

fn part1(input: &str) -> u64 {
    let _ = input;
    0
}

fn part2(input: &str) -> u64 {
    let _ = input;
    0
}

fn main() {
    let input = read_input("input.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    // Fill these in from the puzzle text / once you have the accepted answers.
    // `None` means the test only prints the result instead of asserting.
    const EXAMPLE_PART1: Option<u64> = None;
    const EXAMPLE_PART2: Option<u64> = None;
    const INPUT_PART1: Option<u64> = None;
    const INPUT_PART2: Option<u64> = None;

    fn check(label: &str, got: u64, expected: Option<u64>) {
        println!("{label}: {got}");
        if let Some(expected) = expected {
            assert_eq!(got, expected, "{label}");
        }
    }

    #[test]
    fn part1_example() {
        check("part 1 example", part1(&read_input("example.txt")), EXAMPLE_PART1);
    }

    #[test]
    fn part2_example() {
        check("part 2 example", part2(&read_input("example.txt")), EXAMPLE_PART2);
    }

    #[test]
    fn part1_input() {
        check("part 1 input", part1(&read_input("input.txt")), INPUT_PART1);
    }

    #[test]
    fn part2_input() {
        check("part 2 input", part2(&read_input("input.txt")), INPUT_PART2);
    }
}
RUST

touch "$DIR/input/example.txt" "$DIR/input/input.txt"

if [[ -n "${AOC_SESSION:-}" ]]; then
    echo "Downloading input for day $DAY_NUM..."
    curl -sSf --cookie "session=$AOC_SESSION" \
        -A "github.com/advent_of_code_2026 new_day.sh" \
        -o "$DIR/input/input.txt" \
        "https://adventofcode.com/$YEAR/day/$DAY_NUM/input" \
        || echo "Download failed - paste the input manually into day$DAY/input/input.txt" >&2
fi

echo "Created day$DAY"
echo "  Paste the example into: day$DAY/input/example.txt"
echo "  Paste your input into:  day$DAY/input/input.txt"
echo "  Run tests:  cargo test -p day$DAY -- --nocapture"
echo "  Run:        cargo run -p day$DAY --release"
