// Day 03 AoC
use std::collections::HashSet;
use std::fs;

fn get_potential_vertices(input: &str) -> HashSet<(usize, usize)> {
    let mut vertices: HashSet<(usize, usize)> = HashSet::new();
    for (y, row) in input.lines().enumerate() {
        for (x, c) in row.chars().enumerate() {
            if c == '#' {
                vertices.insert((x, y));
            }
        }
    }

    vertices
}

fn count_squares(vertices: HashSet<(usize, usize)>, input: &str) -> usize {
    let mut squares = 0;

    for (y, row) in input.lines().enumerate() {
        for (x, &c) in row.as_bytes().iter().enumerate() {
            if c == b'#' {
                for i in (x + 1)..row.len() {
                    if row.as_bytes()[i] == b'#' {
                        let side = i - x;

                        if vertices.contains(&(x, y + side))
                            && vertices.contains(&(x + side, y + side))
                        {
                            squares += 1;
                        }
                    }
                }
            }
        }
    }

    squares
}

fn part1(input: &str) -> usize {
    let potential_vertices: HashSet<(usize, usize)> = get_potential_vertices(input);

    let squares = count_squares(potential_vertices, input);

    squares
}

fn part2(input: &str) -> usize {
    0
}

fn main() {
    let input = fs::read_to_string("inputs/day03.txt").expect("Cannot read inputs/day03.txt");

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../inputs/day03_example.txt");

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 2);
    }

    // #[test]
    // fn test_part2() {
    //     assert_eq!(part2(EXAMPLE), 3);
    // }
}
