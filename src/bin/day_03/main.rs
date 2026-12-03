use std::time::Instant;
use std::cmp::max;

fn solve_1(input: &str) -> u32 {
    let lines: Vec<String> = input.split('\n').map(String::from).filter(|line| !line.trim().is_empty()).collect();
    let size = lines.len();
    let mut result = 0;
    for ix in 0..(size - 1) {
        for jy in 0..(size - 1) {
            if lines[ix].chars().nth(jy).unwrap() == '#' {
                for iz in 1..(size - max(ix, jy)) {
                    if lines[ix+iz].chars().nth(jy).unwrap() == '#'
                        && lines[ix].chars().nth(jy+iz).unwrap() == '#'
                        && lines[ix+iz].chars().nth(jy+iz).unwrap() == '#' {
                        result += 1;
                    }
                }
            }
        }
    }
    result
}

fn solve_2(_input: &str) -> u32 { 0 }

fn main() {
    let timer = Instant::now();

    println!("Day 03");

    let file_contents: &str = include_str!("../../../input/day_03.txt");

    print!("1: ");
    println!("{}", solve_1(file_contents));

    print!("2: ");
    println!("{}", solve_2(file_contents));

    println!("t = {:?}", timer.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = r#"
"#;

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

        for (program, expected) in FIXTURES {
            assert_eq!(solve_1(program), expected);
        }
    }

    #[test]
    fn test_solve_2() {
        assert_eq!(solve_2(FIXTURE), 0);
    }
}
