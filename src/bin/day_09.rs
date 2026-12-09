use std::time::Instant;
use std::collections::HashMap;
use std::collections::HashSet;

/**
should go:
^ - 0001 = 1: |, 7, F
< - 0010 = 2: -, F, L
> - 0100 = 4: |, L, J
v - 1000 = 8: -, 7, J
**/
const DIRECTIONS_INCREMENTED: [(usize, usize); 4] = [(0, 1), (1, 0), (1, 2), (2, 1)];

const TRACES: [(usize, char); 7] = [(0, '#'), (2+1, 'J'), (4+1, 'L'), (4+2, '-'), (8+1, '|'), (8+2, '7'), (8+4, 'F')];

fn solve_1(input: &str) -> u64 {
    let board = parse_board(input);
    let board = fix_board(board);
    return calculate_printing_time(board);
}

fn solve_2(_input: &str) -> u64 { 0 }

fn parse_board(input: &str) -> Vec<Vec<char>> {
    let mut board: Vec<Vec<char>> = Vec::new();
    for line in input.lines() {
        if line.trim().is_empty() { continue}
        board.push(line.trim().chars().collect());
    }
    board
}


fn fix_board(old_board: Vec<Vec<char>>) -> Vec<Vec<char>> {
    let height = old_board.len();

    if height == 0{
        return old_board;
    }

    let width = old_board[0].len();

    let trace_rev: HashMap<char, usize> = TRACES.iter().map(|(k, v)| (*v, *k)).collect();

    let mut mapped_board: Vec<Vec<usize>> = old_board.iter().map(|row| {
        let mut mapped_row: Vec<usize> = row.iter().map(|c| *trace_rev.get(c).unwrap_or(&15)).collect();
        mapped_row.insert(0, 0);
        mapped_row.push(0);
        mapped_row
    }).collect();

    mapped_board.insert(0, vec![0; width + 2]);
    mapped_board.push(vec![0; width + 2]);

    let mut to_process: HashSet<(usize, usize)> = HashSet::new();

    for ix in 1..height+1 {
        for jy in 1..width+1 {
            let value = mapped_board[ix][jy];
            if value == 15 {
                if ix == 1 || ix == height || jy == 1 || jy == width {
                    to_process.insert((ix, jy));
                }
            } else {
                for (dx, dy) in DIRECTIONS_INCREMENTED.iter() {
                    let nx = ix + dx - 1;
                    let ny = jy + dy - 1;
                    if mapped_board[nx][ny] == 15 {
                        to_process.insert((nx, ny));
                    }
                }
            }
        }
    }

    while !to_process.is_empty() {
        let current = to_process.iter().next().unwrap().clone();
        to_process.remove(&current);

        if mapped_board[current.0][current.1] != 15 {
            panic!("current {:?} is unexpected {:?}", current, mapped_board[current.0][current.1]);
        }

        let mut traces_score = 0;
        let mut blocked_score = 15;

        let mut blocked_count = 0;
        let mut traces_count = 0;
        let mut empty_neighbors = Vec::new();

        for (pow, (dx, dy)) in DIRECTIONS_INCREMENTED.iter().enumerate() {
            let nx = current.0 + dx - 1;
            let ny = current.1 + dy - 1;
            let neighbor_value = mapped_board[nx][ny];
            let value = 1 << pow;
            let opposite = 1 << (3-pow);

            if neighbor_value < 15 {
                if neighbor_value & opposite == opposite {
                    traces_score += value;
                    traces_count += 1;
                } else {
                    blocked_score -= value;
                    blocked_count += 1;
                }
            } else {
                empty_neighbors.push((nx, ny));
            }
        }

        let score = if blocked_count == 2 { blocked_score } else if traces_count == 2 { traces_score } else { 15 };

        if score < 15 {
            mapped_board[current.0][current.1] = score;
            for neighbor in empty_neighbors {
                to_process.insert(neighbor);
            }
        }

    }

    {
        let mut board = Vec::new();
        let traces: HashMap<usize, char> = TRACES.iter().cloned().collect();
        mapped_board.remove(0);
        mapped_board.pop();
        for mut row in mapped_board {
            row.remove(0);
            row.pop();
            board.push(row.iter().map(|v| *traces.get(&v).unwrap_or(&'.')).collect());
        }
        board
    }
}

fn calculate_printing_time(board: Vec<Vec<char>>) -> u64 {
    let printing_time: HashMap<char, u64> =HashMap::from([
        ('|', 2),
        ('-', 3),
        ('F', 5),
        ('7', 7),
        ('L', 11),
        ('J', 13)
    ]);
    let mut total = 0;
    for ix in 0..board.len() {
        let row = &board[ix];
        for jy in 0..row.len() {
            total += if let Some(time) = printing_time.get(&row[jy]) {
                time * (1 + ix as u64 + jy as u64 * 1000)
            } else {
                0
            };
        }
    }

    total
}


fn main() {
    let timer = Instant::now();

    println!("Day 09");

    let file_contents: &str = include_str!("../../input/day_09.txt");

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
        const FIXTURES: [(&str, u64); 5] = [
            (r#"F-7
|#|
L-J
"#, 50104),
            (r#"F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ
"#, 290521),
            (r#"F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J
"#, 1853455),
            (r#"...#..
......
F...F.
L..7..
......
...#..
"#, 290521),
            (r#"..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
"#, 1853455),
        ];

        for (input, expected) in FIXTURES {
            println!("\ninput:\n{}\nexpected: {}\n", input, expected);
            assert_eq!(solve_1(input), expected);
        }
    }

    #[test]
    fn test_solve_2() {
        const FIXTURES: [(&str, u64); 1] = [
            (r#""#, 0),
        ];

        for (input, expected) in FIXTURES {
            println!("\ninput:\n{}expected:\n{}\n", input, expected);
            assert_eq!(solve_2(input), expected);
        }
    }
}
