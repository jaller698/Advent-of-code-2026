use std::path::PathBuf;

fn read_input(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("input")
        .join(name);
    let input = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("could not read {}: {e}", path.display()));
    assert!(
        !input.trim().is_empty(),
        "{} is empty - paste the puzzle input into it",
        path.display()
    );
    input
}

fn part1(input: &str) -> u64 {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| min_period(l.as_bytes()) as u64)
        .sum()
}

fn min_period(code: &[u8]) -> usize {
    (1..=code.len()).find(|&p| is_period(code, p)).unwrap_or(1) // an empty barcode still needs one instruction
}

fn is_period(code: &[u8], p: usize) -> bool {
    (0..p).all(|start| {
        let mut known = None;
        code[start..]
            .iter()
            .step_by(p)
            .all(|&c| c == b'?' || *known.get_or_insert(c) == c)
    })
}

fn part2(input: &str) -> u64 {
    let code: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    min_period(&code) as u64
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
    const EXAMPLE_PART1: Option<u64> = Some(16);
    const EXAMPLE_PART2: Option<u64> = Some(16);
    const INPUT_PART1: Option<u64> = None;
    const INPUT_PART2: Option<u64> = None;

    fn check(label: &str, got: u64, expected: Option<u64>) {
        println!("{label}: {got}");
        if let Some(expected) = expected {
            assert_eq!(got, expected, "{label}");
        }
    }

    /// Per-barcode answers for the lines of example.txt, from the puzzle text.
    #[test]
    fn part1_example_each_barcode() {
        let expected = [3, 2, 5, 4, 1, 1];
        let input = read_input("example.txt");
        let codes: Vec<&str> = input.lines().collect();
        assert_eq!(codes.len(), expected.len());
        for (code, want) in codes.iter().zip(expected) {
            assert_eq!(min_period(code.as_bytes()), want, "{code}");
        }
    }

    #[test]
    fn part1_example() {
        check(
            "part 1 example",
            part1(&read_input("example.txt")),
            EXAMPLE_PART1,
        );
    }

    #[test]
    fn part2_example() {
        check(
            "part 2 example",
            part2(&read_input("example2.txt")),
            EXAMPLE_PART2,
        );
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
