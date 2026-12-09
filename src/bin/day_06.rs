use std::time::Instant;
use std::collections::{HashMap, HashSet};


fn solve_1(input: &str) -> u32 {
    let mut neighbors: HashMap<u32, HashSet<u32>> = HashMap::new();
    for line in input.lines() {
        let parts = line.split('-').collect::<Vec<&str>>();
        let x: u32 = parts[0].parse().unwrap();
        let yy: Vec<u32> = parts[1].split(',').map(|x| x.parse().unwrap()).collect::<Vec<u32>>();
        for y in yy.iter() {
            neighbors.entry(x).or_insert_with(HashSet::new).insert(*y);
            neighbors.entry(*y).or_insert_with(HashSet::new).insert(x);
        }
    }
    let mut starting_node: u32 = 0;
    let mut coordinates: HashMap<u32, (usize, usize)> = HashMap::new();
    for (x, yy) in neighbors.iter() {
        if yy.len() == 2 {
            starting_node = *x;
            break;
        }
    }
    coordinates.insert(starting_node, (0, 0));
    const CC: [(usize, usize); 2] = [(0,1), (1,0)];
    let yy = neighbors.get(&starting_node).unwrap();
    for (jy, y) in yy.iter().enumerate() {
        coordinates.insert(*y, CC[jy]);
    }
    println!("coordinates: {:?}", coordinates);
    0
}


fn solve_2(_input: &str) -> u32 { 0 }


fn main() {
    let timer = Instant::now();

    println!("Day 06");

    let file_contents: &str = include_str!("../../input/day_06.txt");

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
            (r#"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
"#, 6),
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
            assert_eq!(solve_2(input), expected);
        }
    }
}
