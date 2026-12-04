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
    let input_list = input;
    let mut integer_list: Vec<u64> = Vec::new();
    for line in input_list.lines() {
        let integer = line.parse::<u64>().unwrap();
        integer_list.push(integer);
    }

    let mut counts = std::collections::HashMap::new();
    for &integer in &integer_list {
        *counts.entry(integer).or_insert(0) += 1;
    }

    let mut counts_vec: Vec<(&u64, &u64)> = counts.iter().collect();
    counts_vec.sort_by(|a, b| b.1.cmp(a.1));
    let top_three: Vec<(&u64, &u64)> = counts_vec.into_iter().take(3).collect();

    let mut sum: u64 = 1;
    for (integer, _count) in top_three {
        sum *= integer;
    }
    sum
}

fn part2(input: &str) -> u64 {
    let input_list = input;
    let mut integer_list: Vec<u64> = Vec::new();
    for line in input_list.lines() {
        let integer = line.parse::<u64>().unwrap();
        integer_list.push(integer);
    }

    let mut counts = std::collections::HashMap::new();
    for &integer in &integer_list {
        *counts.entry(integer).or_insert(0) += 1;
    }

    let mut counts_vec: Vec<(&u64, &u64)> = counts.iter().collect();
    counts_vec.sort_by(|a, b| a.1.cmp(b.1));
    let top_three: Vec<(&u64, &u64)> = counts_vec.into_iter().take(3).collect();

    let mut sum: u64 = 1;
    for (integer, _count) in top_three {
        sum *= integer;
    }
    sum
}

fn main() {
    let input = read_input("input.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_PART1: Option<u64> = Some(186276);
    const EXAMPLE_PART2: Option<u64> = Some(193050);
    const INPUT_PART1: Option<u64> = Some(57062816);
    const INPUT_PART2: Option<u64> = Some(163021374);

    fn check(label: &str, got: u64, expected: Option<u64>) {
        println!("{label}: {got}");
        if let Some(expected) = expected {
            assert_eq!(got, expected, "{label}");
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
            part2(&read_input("example.txt")),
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
