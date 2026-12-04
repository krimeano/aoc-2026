use std::collections::HashMap;
use std::collections::HashSet;
use std::time::Instant;

fn count_instructions(line: &str) -> usize {
    let mut known_colors: HashMap<char, HashSet<usize>> = HashMap::new();
    for (ix, c) in line.chars().enumerate() {
        if c != '?' {
            known_colors.entry(c).or_insert(HashSet::new()).insert(ix);
        }
    }

    if known_colors.len() <= 1 {
        return 1;
    }

    for ix in 2..line.len() {
        let mut pattern_colors: HashMap<char, HashSet<usize>> = HashMap::new();

        for c in known_colors.keys() {
            pattern_colors.insert(*c, HashSet::new());

            for pos in known_colors[c].iter() {
                pattern_colors.get_mut(c).unwrap().insert(pos % ix);
            }
        }

        let mut positions_taken: HashSet<usize> = HashSet::new();
        let mut collision   = false;

        for c in pattern_colors.keys() {
            for pos in pattern_colors[c].iter() {
                if positions_taken.contains(pos) {
                    collision = true;
                    break;
                }
                positions_taken.insert(*pos);
            }
        }

        if !collision {
            return ix;
        }
    }

    return line.len();
}

fn solve_1(input: &str) -> usize {
    let mut result = 0;
    for line in input.lines() {
        if !line.trim().is_empty() {
            result += count_instructions(line.trim());
        }
    }
    result
}


fn solve_2(input: &str) -> usize {
    let line: &str = &input.lines()
        .map(|x| x.trim())
        .filter(|x| !x.is_empty())
        .collect::<Vec<&str>>()
        .join(&"");

    count_instructions(line)
}


fn main() {
    let timer = Instant::now();

    println!("Day 04");

    let file_contents: &str = include_str!("../../input/day_04.txt");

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
        const TEST_INPUT: &str = r#"rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
"#;

        const FIXTURES: [(&str, usize); 6] = [
            ("???", 1),
            ("??b?????", 1),
            ("rgbrgbrgbr", 3),
            ("?rv", 2),
            ("o??v???y", 5),
            ("??bg?v??", 4),
        ];

        for (program, expected) in FIXTURES {
            assert_eq!(solve_1(program), expected);
        }

        assert_eq!(solve_1(TEST_INPUT), 16);

    }

    #[test]
    fn test_solve_2() {
        const TEST_INPUT: &str = r#"rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
"#;
        assert_eq!(solve_2(TEST_INPUT), 16);
    }
}
