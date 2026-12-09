use std::time::Instant;


fn solve_1(_input: &str) -> u32 { 0 }


fn solve_2(_input: &str) -> u32 { 0 }


fn main() {
    let timer = Instant::now();

    println!("Day 00");

    let file_contents: &str = include_str!("../../input/day_00.txt");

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
        const FIXTURES: [(&str, u32); 1] = [
            (r#""#, 0),
        ];

        for (input, expected) in FIXTURES {
            println!("input: \n{}\nexpected: {}", input, expected);
            assert_eq!(solve_1(input), expected);
        }
    }

    #[test]
    fn test_solve_2() {
        const FIXTURES: [(&str, u32); 1] = [
            (r#""#, 0),
        ];

        for (input, expected) in FIXTURES {
            println!("input: \n{}\nexpected: {}", input, expected);
            assert_eq!(solve_2(input), expected);
        }
    }
}
