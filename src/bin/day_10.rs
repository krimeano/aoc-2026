use std::time::Instant;
use std::collections::HashSet;

const DIRECTIONS: [char; 4] = ['U', 'D', 'L', 'R'];

fn solve_1(input: &str) -> usize { solve_general(input, false) }

fn solve_2(input: &str) -> usize { solve_general(input, true   ) }

fn solve_general(input: &str, all_together: bool) -> usize {
    let mut total = 1;
    let mut region = Vec::new();
    for line in input.lines() {
        let row = line.trim();
        if row.is_empty() {
            total *= solve_region(&region, all_together);
            region = Vec::new();
        } else {
            region.push(row);
        }
    }
    if !region.is_empty() {
        total *= solve_region(&region, all_together);
    }
    total
}

fn solve_region(region: &[&str], all_together: bool) -> usize {
    println!("\nregion\n{}", region.join("\n"));
    let height = region.len();
    if height == 0 { return 0; }
    let width = region[0].len();
    if width == 0 { return 0; }
    let mut robots = Vec::new();

    for ix in 0..height {
        for jy in 0..width {
            let c = region[ix].chars().nth(jy).unwrap();
            if c == '@' {
                // println!("found @ at ({}, {})", ix, jy);
                robots.push((ix, jy));
            }
        }
    }

    let mut total = 0;

    if all_together {
        total = find_path_length(region, robots).unwrap();
    } else {
        for (ix, jy) in robots {
            total += find_path_length(region, vec![(ix, jy)]).unwrap();
        }
    }
    total
}

fn find_path_length(region: &[&str], start: Vec<(usize, usize)>) -> Option<usize> {
    let mut visited = HashSet::new();
    let mut wave = vec![start.clone()];
    visited.insert(str_state(&start));
    let mut length = 0;

    while !wave.is_empty() {
        length += 1;
        let mut new_wave = HashSet::new();

        while !wave.is_empty() {
            let robots = wave.remove(0);

            let current_state = str_state(&robots);
            visited.insert(current_state);

            for d in DIRECTIONS {
                let mut new_robots = Vec::new();

                for robot in &robots {
                    let new_robot = match d {
                        'U' => (robot.0 - 1, robot.1),
                        'D' => (robot.0 + 1, robot.1),
                        'L' => (robot.0, robot.1 - 1),
                        'R' => (robot.0, robot.1 + 1),
                        _ => panic!("invalid direction {}", d),
                    };

                    let c = region[new_robot.0].chars().nth(new_robot.1).unwrap();
                    new_robots.push(if c == '#' { *robot } else { new_robot });
                }

                let new_state = str_state(&new_robots);
                if visited.contains(&new_state) { continue; } // no change or already visited

                if new_robots.iter()
                    .all(|(x, y)| region[*x].chars().nth(*y).unwrap() == 'S') {
                    return Some(length);
                }

                new_wave.insert(new_robots);
            }
        }

        wave = new_wave.into_iter().collect();
    }
    None
}

fn str_state(state: &Vec<(usize, usize)>) -> String {
    state.iter().map(|(x, y)| format!("({},{})", x, y)).collect::<Vec<String>>().join(";")
}

fn main() {
    let timer = Instant::now();

    println!("Day 10");

    let file_contents: &str = include_str!("../../input/day_10.txt");

    print!("1: ");
    println!("{}", solve_1(file_contents));

    print!("2: ");
    println!("{}", solve_2(file_contents));

    println!("t = {:?}", timer.elapsed());
}


#[cfg(test)]
mod tests {
    use super::*;
    const TEST_INPUT: &str = r#"###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
"#;
    #[test]
    fn test_solve_1() {

        const FIXTURES: [(&str, usize); 1] = [
            (TEST_INPUT, 48384),
        ];

        for (input, expected) in FIXTURES {
            println!("input: \n{}\nexpected: {}", input, expected);
            assert_eq!(solve_1(input), expected);
        }
    }

    #[test]
    fn test_solve_2() {
        const FIXTURES: [(&str, usize); 1] = [
            (TEST_INPUT, 21 * 16 * 34),
        ];

        for (input, expected) in FIXTURES {
            println!("input: \n{}\nexpected: {}", input, expected);
            assert_eq!(solve_2(input), expected);
        }
    }
}
