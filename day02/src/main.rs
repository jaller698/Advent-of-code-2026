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
    let program_instructions: Vec<char> = input.trim().chars().collect();
    let mut current_letter = 'r';
    let order = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut traveled_distance = 0;
    for i in 0..program_instructions.len() {
        let instruction = program_instructions[i];
        if instruction == current_letter {
            traveled_distance += order.len() as u64;
        } else {
            let current_index = order.iter().position(|&x| x == current_letter).unwrap();
            let target_index = order.iter().position(|&x| x == instruction).unwrap();
            let clockwise_distance = (target_index + order.len() - current_index) % order.len();
            traveled_distance += clockwise_distance as u64;
            current_letter = instruction;
        }
    }
    traveled_distance
}

fn part2(input: &str) -> u64 {
    let order = ['r', 'v', 'b', 'g', 'y', 'o'];
    let mut program_instructions: Vec<char> = input.trim().chars().collect();
    program_instructions.sort_by_key(|&c| order.iter().position(|&x| x == c).unwrap());
    let input_sorted: String = program_instructions.iter().collect();
    part1(&input_sorted)
}

fn main() {
    let input = read_input("input.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE1_PART1: Option<u64> = Some(11);
    const EXAMPLE2_PART1: Option<u64> = Some(30);
    const EXAMPLE3_PART1: Option<u64> = Some(35);
    const EXAMPLE1_PART2: Option<u64> = Some(33);
    const EXAMPLE2_PART2: Option<u64> = Some(55);
    const EXAMPLE3_PART2: Option<u64> = Some(103);
    const INPUT_PART1: Option<u64> = Some(3341);
    const INPUT_PART2: Option<u64> = Some(5497);

    fn check(label: &str, got: u64, expected: Option<u64>) {
        println!("{label}: {got}");
        if let Some(expected) = expected {
            assert_eq!(got, expected, "{label}");
        }
    }

    #[test]
    fn part1_example1() {
        check(
            "part 1 example",
            part1(&read_input("example_1.txt")),
            EXAMPLE1_PART1,
        );
    }

    #[test]
    fn part1_example2() {
        check(
            "part 1 example",
            part1(&read_input("example_2.txt")),
            EXAMPLE2_PART1,
        );
    }
    #[test]
    fn part1_example3() {
        check(
            "part 1 example",
            part1(&read_input("example_3.txt")),
            EXAMPLE3_PART1,
        );
    }

    #[test]
    fn part2_example1() {
        check(
            "part 2 example",
            part2(&read_input("part_2_example_1.txt")),
            EXAMPLE1_PART2,
        );
    }

    #[test]
    fn part2_example2() {
        check(
            "part 2 example",
            part2(&read_input("part_2_example_2.txt")),
            EXAMPLE2_PART2,
        );
    }
    #[test]
    fn part2_example3() {
        check(
            "part 2 example",
            part2(&read_input("part_2_example_3.txt")),
            EXAMPLE3_PART2,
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
