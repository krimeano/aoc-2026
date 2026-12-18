use std::time::Instant;


fn solve_1(input: &str) -> i64 {
    let mut acc: i64 = 2026;
    for line in input.lines() {
        let clean = line.trim().trim_start_matches("acc = ");
        if clean.is_empty() {
           continue
        }
        let (action, condition) = clean.split_once(" if ").unwrap_or((clean, ""));
        if !condition.is_empty() {
            let parts = condition.split_whitespace().collect::<Vec<&str>>();
            let left = if parts[0] == "acc" { acc } else { parts[0].parse::<i64>().unwrap() };
            let right = if parts[2] == "acc" { acc } else { parts[2].parse::<i64>().unwrap() };
            if !match parts[1] {
                "<" => left < right,
                ">" => left > right,
                _ => panic!("Unknown operator: {}", parts[1]),
            } {
                continue;
            }
        }
        let parts = action.split_whitespace().collect::<Vec<&str>>();
        let left = if parts[0] == "acc" { acc } else { parts[0].parse::<i64>().unwrap() };
        let right = if parts[2] == "acc" { acc } else { parts[2].parse::<i64>().unwrap() };
        acc = match parts[1] {
            "+" => left + right,
            "-" => left - right,
            _ => panic!("Unknown operator: {}", parts[1]),
        }
    }
    acc
}


fn solve_2(_input: &str) -> i64 { 0 }


fn main() {
    let timer = Instant::now();

    println!("Day 11");

    let file_contents: &str = include_str!("../../input/day_11.txt");

    print!("1: ");
    println!("{}", solve_1(file_contents));

    print!("2: ");
    println!("{}", solve_2(file_contents));

    println!("t = {:?}", timer.elapsed());
}


#[cfg(test)]
mod tests {
    use super::*;
    const FIXTURE: &str = r#"acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
"#;

    #[test]
    fn test_solve_1() {
        const FIXTURES: [(&str, i64); 1] = [
            (FIXTURE, 3545),
        ];

        for (input, expected) in FIXTURES {
            println!("input: \n{}\nexpected: {}", input, expected);
            assert_eq!(solve_1(input), expected);
        }
    }

    #[test]
    fn test_solve_2() {
        const FIXTURES: [(&str, i64); 1] = [
            (FIXTURE, 40),
        ];

        for (input, expected) in FIXTURES {
            println!("input: \n{}\nexpected: {}", input, expected);
            assert_eq!(solve_2(input), expected);
        }
    }
}
