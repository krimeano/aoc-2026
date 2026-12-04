use std::time::Instant;
use std::cmp::max;
use std::collections::HashMap;

fn get_trees(input: &str) -> (usize, HashMap<usize, HashMap<usize, usize>>) {
    let lines: Vec<&str> = input
        .split('\n')
        .filter(|line| !line.trim().is_empty())
        .collect();

    let size = lines.len();

    let mut trees: HashMap<usize, HashMap<usize, usize>> = HashMap::new();

    for ix in 0..size {
        let mut row: HashMap<usize, usize> = HashMap::new();
        for jy in 0..size {
            if lines[ix].chars().nth(jy).unwrap() == '#' {
                row.insert(jy, 1);
            }
        }
        trees.insert(ix, row);
    }

    (size, trees)
}

fn solve_1(input: &str) -> u32 {
    let (size, trees) = get_trees(input);
    let mut result = 0;
    for ix in trees.keys() {
        let row = trees.get(ix).unwrap();
        for jy in row.keys() {
            for iz in 1..(size - max(ix, jy)) {
                if trees.get(&(ix+iz)).unwrap().contains_key(&jy)
                    && trees.get(&ix).unwrap().contains_key(&(jy+iz))
                    && trees.get(&(ix+iz)).unwrap().contains_key(&(jy+iz)) {
                    result += 1;
                }
            }
        }
    }

    result
}

fn solve_2(input: &str) -> u32 {
    let (size, trees) = get_trees(input);
    print_trees(size, &trees);
    0
}

fn print_trees(size: usize, trees: &HashMap<usize, HashMap<usize, usize>>) {
    print!("TREES:");
    for ix in 0..size {
        let row = trees.get(&ix).unwrap();
        for jy in 0..size {
            if row.contains_key(&jy) {
                print!("#");
            } else {
                print!(".");
            }
        }
        println!();
    }
    println!("{:?}", size);
    println!("{:?}", trees);
}

fn main() {
    let timer = Instant::now();

    println!("Day 03");

    let file_contents: &str = include_str!("../../input/day_03.txt");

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
        const FIXTURES: [(&str, u32); 11] = [
            (r#"
#...#
.....
.....
.....
#...#
"#,
             1),
            (r#"
.#..#
.....
.....
.#..#
.....
"#,
             1),
            (r#"
.....
.....
.##..
.##..
.....
"#,
             1),
            (r#"
#.###
.##.#
##.##
.#.#.
.##.#
"#,
             1),
            (r#"
#...#
.....
.....
.....
#...#
"#,
             1),
            (r#"
#..#
.##.
.##.
#..#
"#,
             2),
            (r#"
#...#
.....
..#.#
.....
#.#.#
"#,
             2),
            (r#"
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
"#,
             2),
            (r#"
.##..
.##.#
.....
#.##.
..##.
"#,
             2),
            (r#"
#.#.#
.....
#.#.#
.....
#.#.#
"#,
             5),
            (r#"
#####
#####
#####
#####
#####
"#,
             30),

        ];

        for (input, expected) in FIXTURES {
            assert_eq!(solve_1(input), expected);
        }
    }

    #[test]
    fn test_solve_2() {
        const FIXTURES: [(&str, u32); 8] = [
            (r#"
#...#
.....
.....
.....
#...#
"#,
             1),
            (r#"
.#...
....#
.....
#....
...#.
"#,
             1),
            (r#"
..#..
.....
#...#
.....
..#..
"#,
             1),
            (r#"
....#..
.......
#......
.......
......#
.......
..#....
"#,
             1),
            (r#"
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
"#,
             6),
            (r#"
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
"#,
             6),
            (r#"
#.###
.##.#
##.##
.#.#.
.##.#
"#,
             5),
            (r#"
#######
#######
#######
#######
#######
#######
#######
"#,
             196),
];
        for (input, expected) in FIXTURES {
            assert_eq!(solve_2(input), expected);
        }
    }
}
