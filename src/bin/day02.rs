use std::fs;

fn part1(input: &str) -> usize {
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .count();

    let program: Vec<char> = input.trim().chars().collect();
    let waypoints: Vec<char> = "roygbv".chars().collect();

    let mut steps: usize = 0;

    for c in program {
        steps += next_waypoint_distance(c, &waypoints, steps);
    }
    steps
}

fn next_waypoint_distance(c: char, waypoints: &[char], pos: usize) -> usize {
    let len = waypoints.len();
    let mut next_pos = pos + 1;
    let mut distance = 1;

    while waypoints[next_pos % len] != c {
        next_pos += 1;
        distance += 1;
    }

    distance
}

fn part2(input: &str) -> usize {
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .count();

    let waypoints: Vec<char> = "roygbv".chars().collect();
    let program: Vec<char> = input.trim().chars().collect();

    let mut pool: Vec<char> = program;
    let mut steps: usize = 0;

    while !pool.is_empty() {
        let mut best_idx = 0;
        let mut best_dist = next_waypoint_distance(pool[0], &waypoints, steps);

        for (i, &c) in pool.iter().enumerate().skip(1) {
            let dist = next_waypoint_distance(c, &waypoints, steps);
            if best_dist < dist {
                best_dist = dist;
                best_idx = i;
            }
        }

        pool.swap_remove(best_idx);
        steps += best_dist;
    }

    steps
}

fn main() {
    let input = fs::read_to_string("inputs/day02.txt").expect("Cannot read inputs/day02.txt");

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
