use std::time::Instant;
use std::collections::HashSet;

fn solve_1(input: &str) -> usize     {
    let mut total = 1;
    let mut region = Vec::new();
    for line in input.lines() {
        let row = line.trim();
        if row.is_empty() {
            total *= solve_region(&region);
            region = Vec::new();
        } else {
            region.push(row);
        }
    }
    if !region.is_empty() {
        total *= solve_region(&region);
    }
    total
}

fn solve_2(_input: &str) -> usize { 0 }

fn solve_region(region: &[&str]) -> usize {
    // println!("\nregion\n{}", region.join("\n"));
    let height = region.len();
    if height == 0 { return 0; }
    let width = region[0].len();
    if width == 0 { return 0; }
    let mut total = 0;
    for ix in 0..height {
        for jy in 0..width {
            let c = region[ix].chars().nth(jy).unwrap();
            if c == 'S' {
                // println!("found S at ({}, {})", ix, jy);
                total += find_path_length(region, (ix, jy)).unwrap();
            }
        }
    }
    total
}

fn find_path_length(region: &[&str], start: (usize, usize)) -> Option<usize> {
    let mut visited = HashSet::new();
    let mut wave = vec![start];
    visited.insert(start);
    let mut length = 0;
    while !wave.is_empty() {
        length += 1;
        let mut new_wave = HashSet::new();

        while !wave.is_empty() {
            let item = wave.remove(0);
            // println!("item {:?}", item);
            visited.insert(item.clone());
            for n in get_neighbors(item) {
                let (nx, ny) = n;
                let c = region[nx].chars().nth(ny).unwrap();
                if c == '#' || visited.contains(&(nx, ny)) { continue; }
                // println!("\tneighbor {:?} = {:?}", n, c);

                if c == '@' {
                    // println!("found @ at ({}, {}), length = {}", nx, ny, length);
                    return Some(length);
                }

                new_wave.insert((nx, ny));
            }
        }

        wave = new_wave.into_iter().collect();
    }
    None
}

fn get_neighbors(pos: (usize, usize)) -> Vec<(usize, usize)> {
    return vec![
        (pos.0-1, pos.1),
        (pos.0 + 1, pos.1),
        (pos.0, pos.1 - 1),
        (pos.0, pos.1 + 1),
    ];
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

    #[test]
    fn test_solve_1() {
        const FIXTURES: [(&str, usize); 1] = [
            (r#"###################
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
"#, 48384),
        ];

        for (input, expected) in FIXTURES {
            println!("input: \n{}\nexpected: {}", input, expected);
            assert_eq!(solve_1(input), expected);
        }
    }

    #[test]
    fn test_solve_2() {
        const FIXTURES: [(&str, usize); 1] = [
            (r#""#, 0),
        ];

        for (input, expected) in FIXTURES {
            println!("input: \n{}\nexpected: {}", input, expected);
            assert_eq!(solve_2(input), expected);
        }
    }
}
