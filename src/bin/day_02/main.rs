use std::collections::HashMap;
use std::time::Instant;


const PATTERN: &str = "roygbv";


fn pattern_map() -> std::collections::HashMap<char, i32> {
    let mut map = std::collections::HashMap::new();
    for (i, c) in PATTERN.chars().enumerate() {
        map.insert(c, i as i32);
    }
    map
}


fn solve_1(input: &str) -> i32 {
    let map = pattern_map();
    let pattern_size = PATTERN.len() as i32;
    let mut current = 0;
    let mut result = 0;

    for c in input.chars() {
        let next = *map.get(&c).unwrap();

        result += next - current;

        if next <= current {
            result += pattern_size;
        }

        current = next;
    }

    result
}


fn solve_2(input: &str) -> u32 {
    let mut count_chars: HashMap<char, u32> = HashMap::new();
    for c in input.chars() {
        *count_chars.entry(c).or_insert(0) += 1;
    }
    let size = PATTERN.len();
    let mut cur = size;
    let mut result = 0;
    let mut shift = 0;

    while cur > 0 {
        let fixed_cur = cur % size;

        let c = PATTERN.chars().nth(fixed_cur).unwrap();
        if let Some(count) = count_chars.get(&c) {
            result += count * (size as u32) - shift;
            shift = 1;
        } else {
            shift += 1;
        }

        cur -= 1;
    }
    result
}


fn main() {
    let timer = Instant::now();

    println!("Day 02");
    let file_contents: &str = include_str!("../../../input/day_02.txt").trim();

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
        const FIXTURES: [(&str, i32); 4] = [
            ("obbvb", 16),
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35),
        ];

        for (program, expected) in FIXTURES {
            assert_eq!(solve_1(program), expected);
        }
    }

    #[test]
    fn test_solve_2() {
        const FIXTURES: [(&str, u32); 4] = [
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ];
        for (program, expected) in FIXTURES {
            assert_eq!(solve_2(program), expected);
        }
    }
}
