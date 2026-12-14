use std::time::Instant;

fn solve_1(input: &str) -> usize {
    let rows = input
        .split('\n')
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.trim().chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>();

    let height = rows.len();

    if height == 0 {
        return 0;
    }

    let width = rows[0].len();

    let mut result = 0;

    for ix0 in 0..height-1 {
        for jy0 in 0..width-1 {
            if rows[ix0][jy0] != '#' {
                continue;
            }
            for ix1 in ix0+1..height {
                if rows[ix1][jy0] != '#' {
                    continue;
                }
                let jy1 = jy0 + ix1 - ix0;
                if jy1 >= width {
                    break;
                }
                if rows[ix0][jy1] == '#' && rows[ix1][jy1] == '#' {
                    result += 1
                }
            }
        }

    }
    result
}

fn solve_2(_input: &str) -> usize {
    0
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
        const FIXTURES: [(&str, usize); 11] = [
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
        const FIXTURES: [(&str, usize); 8] = [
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
        for (input, _expected) in FIXTURES {
            assert_eq!(solve_2(input), 0);
        }
    }
}
