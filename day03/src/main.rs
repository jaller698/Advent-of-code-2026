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
    let rows: Vec<&str> = input.lines().filter(|l| !l.trim().is_empty()).collect();
    let width = rows.iter().map(|l| l.len()).max().unwrap_or(0);
    let words = width.div_ceil(64);

    let bits: Vec<Vec<u64>> = rows
        .iter()
        .map(|line| {
            let mut row = vec![0u64; words];
            for (c, b) in line.bytes().enumerate() {
                if b == b'#' {
                    row[c / 64] |= 1 << (c % 64);
                }
            }
            row
        })
        .collect();

    let mut count = 0u64;
    let mut m = vec![0u64; words];
    for r in 0..bits.len() {
        for k in 1..(bits.len() - r).min(width) {
            for (i, w) in m.iter_mut().enumerate() {
                *w = bits[r][i] & bits[r + k][i];
            }
            count += count_shifted_overlap(&m, k) as u64;
        }
    }
    count
}

fn count_shifted_overlap(m: &[u64], k: usize) -> u32 {
    let (q, s) = (k / 64, k % 64);
    let word = |i: usize| m.get(i).copied().unwrap_or(0);
    (0..m.len())
        .map(|i| {
            let shifted = if s == 0 {
                word(i + q)
            } else {
                (word(i + q) >> s) | (word(i + q + 1) << (64 - s))
            };
            (m[i] & shifted).count_ones()
        })
        .sum()
}

fn part2(input: &str) -> u64 {
    let rows: Vec<&str> = input.lines().filter(|l| !l.trim().is_empty()).collect();
    let h = rows.len();
    let width = rows.iter().map(|l| l.len()).max().unwrap_or(0);
    let words = width.div_ceil(64);

    let bits: Vec<Vec<u64>> = rows
        .iter()
        .map(|line| {
            let mut row = vec![0u64; words];
            for (c, b) in line.bytes().enumerate() {
                if b == b'#' {
                    row[c / 64] |= 1 << (c % 64);
                }
            }
            row
        })
        .collect();

    let mut count = 0u64;
    for r in 0..h {
        for a in 1..h - r {
            for b in 0..(h - r - a).min(width) {
                let corners = [
                    (&bits[r], 0isize),
                    (&bits[r + a], b as isize),
                    (&bits[r + a + b], b as isize - a as isize),
                    (&bits[r + b], -(a as isize)),
                ];
                for i in 0..words {
                    let base = (i * 64) as isize;
                    let mut w = !0u64;
                    for (row, shift) in corners {
                        w &= bits_from(row, base + shift);
                    }
                    count += w.count_ones() as u64;
                }
            }
        }
    }
    count
}

fn bits_from(row: &[u64], pos: isize) -> u64 {
    let word = |i: isize| {
        if i < 0 {
            0
        } else {
            row.get(i as usize).copied().unwrap_or(0)
        }
    };
    let (q, s) = (pos.div_euclid(64), pos.rem_euclid(64) as u32);
    if s == 0 {
        word(q)
    } else {
        (word(q) >> s) | (word(q + 1) << (64 - s))
    }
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
        let expected = [1, 1, 1, 1, 2, 2, 2, 2, 5, 30];
        let input = read_input("example.txt");
        let maps: Vec<&str> = input.split("\n\n").collect();
        assert_eq!(maps.len(), expected.len(), "number of example maps");
        for (i, (map, want)) in maps.iter().zip(expected).enumerate() {
            assert_eq!(part1(map), want, "example map {}:\n{map}", i + 1);
        }
        let _ = EXAMPLE_PART1;
    }

    #[test]
    fn part2_example() {
        let expected = [1, 1, 1, 1, 6, 6, 5, 196];
        let input = read_input("example2.txt");
        let maps: Vec<&str> = input.split("\n\n").collect();
        assert_eq!(maps.len(), expected.len(), "number of example maps");
        for (i, (map, want)) in maps.iter().zip(expected).enumerate() {
            assert_eq!(part2(map), want, "example map {}:\n{map}", i + 1);
        }
        let _ = EXAMPLE_PART2;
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
