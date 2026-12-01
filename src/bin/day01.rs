// Day 01
use std::collections::HashMap;
use std::fs;

enum Order {
    ASC,
    DESC,
}

fn frequency_calc(numbers: &[i32], order: Order) -> Vec<(i32, usize)> {
    let mut freq: HashMap<i32, usize> = HashMap::new();

    for &n in numbers {
        *freq.entry(n).or_insert(0) += 1;
    }

    let mut ordered: Vec<(i32, usize)> = freq.into_iter().collect();

    match order {
        Order::DESC => {
            ordered.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        }
        Order::ASC => {
            ordered.sort_by(|a, b| a.1.cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
        }
    }

    ordered
}

fn part1(input: &str) -> i32 {
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .count();

    let numbers: Vec<i32> = input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| l.parse::<i32>().expect("Not a number"))
        .collect();

    let ordered_by_freq = frequency_calc(&numbers, Order::DESC);

    let first = ordered_by_freq[0].0;
    let second = ordered_by_freq[1].0;
    let third = ordered_by_freq[2].0;

    return first * second * third;
}

fn part2(input: &str) -> i32 {
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .count();

    let numbers: Vec<i32> = input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| l.parse::<i32>().expect("Not a number"))
        .collect();

    let ordered_by_freq = frequency_calc(&numbers, Order::ASC);

    let first = ordered_by_freq[0].0;
    let second = ordered_by_freq[1].0;
    let third = ordered_by_freq[2].0;

    return first * second * third;
}

fn main() {
    let input = fs::read_to_string("inputs/day01.txt").expect("Cannot read inputs/day01.txt");
    let example = fs::read_to_string("inputs/day01_example.txt")
        .expect("Cannot read inputs/day01_example.txt");

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
    57
    57
    55
    57
    76
    78
    57
    45
    43
    78
    43
    76
    43
    78
    57
    45
    57
    76
    43
    43
    76
    ";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 3);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 3);
    }
}
