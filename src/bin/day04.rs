// Day04
use std::fs;

fn build_barcode(row: &str) -> usize {
    let chars: Vec<char> = row.chars().collect();
    let len = chars.len();

    for k in 1..=len {
        let mut pattern = vec![None; k];
        let mut conflict = false;

        for (i, &ch) in chars.iter().enumerate() {
            if ch == '?' {
                continue;
            }

            let slot = i % k;
            match pattern[slot] {
                None => pattern[slot] = Some(ch),
                Some(existing) if existing == ch => {}
                Some(_) => {
                    conflict = true;
                    break;
                }
            }
        }

        if !conflict {
            return k;
        }
    }
    len
}

fn part1(input: &str) -> usize {
    let mut instructions_count = 0;

    for row in input.lines() {
        let instruction_needed: usize = build_barcode(row);

        instructions_count += instruction_needed;
    }

    instructions_count
}

fn part2(input: &str) -> usize {
    let row = input.lines().collect::<String>();

    let instructions_count = build_barcode(&row);

    instructions_count
}

fn main() {
    let input = fs::read_to_string("inputs/day04.txt").expect("Cannot read inputs/day04.txt");

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../inputs/day04_example.txt");

    // #[test]
    // fn test_part1() {
    //     assert_eq!(part1(EXAMPLE), 16);
    // }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 16);
    }
}
