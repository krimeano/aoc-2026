use std::time::Instant;

fn parse_input(input: &str) -> (&str, usize, usize) {
    let mut password_start: usize = 0;
    let mut password_length: usize = 0;
    let mut seed: &str = "";
    for line in input.lines() {
        let parts = line.split(": ").map(|s| s.trim()).collect::<Vec<&str>>();
        match parts[0] {
            "Seed" => seed = parts[1],
            "Password start" => password_start = parts[1].parse::<usize>().unwrap(),
            "Password length" => password_length = parts[1].parse::<usize>().unwrap(),
            _ => {}
        }
    }
    return (seed, password_start, password_length);
}

fn solve_1(input: &str) -> String {
    let (seed, password_start, password_length) = parse_input(input);
    let seed_length = seed.len();
    let steps = (((1.0 + 8.0 * (password_start + password_length - seed_length) as f64).sqrt() - 1.0) / 2.0).ceil() as usize;
    let total_length = seed_length + steps * (steps + 1) / 2;

    let mut filled: Vec<char> = vec!['_'; total_length];
    for ix in 0..seed_length {
        filled[ix] = seed.chars().nth(ix).unwrap();
    }
    let mut base = seed_length;
    for step in 1..=steps {
        for ix in 0..step {
            filled[base + ix] = filled[(step - 1) * 2 - ix];
        }
        base += step;
    }
    let result = filled.clone().get(password_start-1..password_start + password_length-1).unwrap().into_iter().collect::<String>();
    result
}


fn solve_2(input: &str) -> String {
    const ADDITION: usize = 100000000000000;
    let input_data = parse_input(input);
    let mut out = String::new();
    for ix in 0..input_data.2 {
        out.push(get_char(input_data.0, ADDITION + input_data.1 + ix));
    }
    return out
}


fn get_char(seed: &str, ix: usize) -> char {
    let seed_length = seed.len();
    if seed_length == 0 {
        return '?';
    }
    if seed_length == 1 {
        return seed.chars().nth(0).unwrap();
    }

    if ix <= seed_length {
        return seed.chars().nth(ix-1).unwrap();
    }

    let n = (((1.0 + 8.0 * (ix - seed_length) as f64).sqrt() - 1.0) / 2.0).ceil() as usize;
    let new_ix = n * (n + 1) / 2 + n + seed_length - ix;
    get_char(seed, new_ix)
}


fn main() {
    let timer = Instant::now();

    println!("Day 08");

    let file_contents: &str = include_str!("../../input/day_08.txt");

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
        const FIXTURES: [(&str, &str); 1] = [
            (r#"Seed: abcde
Password start: 60
Password length: 8
"#, "dceacbed"),
        ];

        for (input, expected) in FIXTURES {
            assert_eq!(solve_1(input), expected);
        }
    }

    #[test]
    fn test_solve_2() {
        const FIXTURES: [(&str, &str); 1] = [
            (r#"Seed: abcde
Password start: 60
Password length: 8
"#, "edebcaac"),
        ];

        for (input, expected) in FIXTURES {
            assert_eq!(solve_2(input), expected);
        }
    }
}
