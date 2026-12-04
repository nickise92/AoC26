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

fn count_all_squares(vertices: HashSet<(usize, usize)>) -> usize {
    let mut squares = 0;

    for &a in &vertices {
        for &b in &vertices {
            if b.0 > a.0 && b.1 >= a.1 {
                let x1 = a.0 as isize;
                let y1 = a.1 as isize;
                let x2 = b.0 as isize;
                let y2 = b.1 as isize;

                let x3 = x2 - x1;
                let y3 = y2 - y1;

                let cx: isize = x2 - y3;
                let cy: isize = y2 + x3;

                if cx >= 0 && cy >= 0 {
                    let third_vertex = (cx as usize, cy as usize);
                    if vertices.contains(&third_vertex) {
                        let dx: isize = x1 - y3;
                        let dy: isize = y1 + x3;
                        if dx >= 0 && dy >= 0 {
                            let fourth_vertex = (dx as usize, dy as usize);
                            if vertices.contains(&fourth_vertex) {
                                squares += 1;
                            }
                        }
                    } else {
                        continue;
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
    let potential_vertices: HashSet<(usize, usize)> = get_potential_vertices(input);
    let squares = count_all_squares(potential_vertices);
    squares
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

    // #[test]
    // fn test_part1() {
    //     assert_eq!(part1(EXAMPLE), 2);
    // }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 5);
    }
}
