use std::time::Instant;
use std::collections::HashMap;
use std::collections::HashSet;

fn solve_1(input: &str) -> (i32,i32) {
    let mut dependencies_count: HashMap<&str, u32> = HashMap::new();
    let mut dependant: HashMap<&str, HashSet<&str>> = HashMap::new();
    let mut items: HashMap<&str, HashSet<&str>> = HashMap::new();
    let mut queue: Vec<&str> = Vec::new();

    for row in input.lines() {
        let statement = row.trim();
        if statement.is_empty() {
            continue
        }
        let (item, tail) = statement.split_once(" is ").unwrap_or_else(|| panic!("Invalid statement: {}", statement));

        let contains_items = items.entry(statement).or_insert_with(HashSet::new);
        dependant.entry(item).or_insert_with(HashSet::new).insert(statement);
        contains_items.insert(item);

        let count= if tail.starts_with("at ") {
            queue.push(statement);
            1
        } else if tail.starts_with("between ") {
            let between = tail.strip_prefix("between ").unwrap();
            let (a, b) = between.split_once(" and ").unwrap_or_else(|| panic!("Invalid between statement: {}", between));
            dependant.entry(a).or_insert_with(HashSet::new).insert(statement);
            contains_items.insert(a);
            dependant.entry(b).or_insert_with(HashSet::new).insert(statement);
            contains_items.insert(b);
            3
        } else {
            let (_, b) = tail.split_once(" from ").unwrap_or_else(|| panic!("Invalid from statement: {}", tail));
            dependant.entry(b).or_insert_with(HashSet::new).insert(statement);
            contains_items.insert(b);
            2
        };
        dependencies_count.insert(statement, count);
    }

    // print!("queue: {:?}\n", queue);
    // println!("Dependencies count: {:?}", dependencies_count);
    // println!("dependant: {:?}", dependant);
    // println!("items: {:?}", items);

    let mut values: HashMap<&str, (i32,i32)> = HashMap::new();

    while !queue.is_empty() {
        let statement = queue.remove(0);
        let (item, tail) = statement.split_once(" is ").unwrap_or_else(|| panic!("Invalid statement: {}", statement));
        // println!("item: {:?}", item);
        // println!("tail: {:?}", tail);
        let mut calculated_items: Vec<&str> = Vec::new();
        if tail.starts_with("at ") {
            let coords = tail.strip_prefix("at ").unwrap();
            let (x, y) = coords.split_once(",").unwrap_or_else(|| panic!("Invalid at statement: {}", coords));
            let x: i32 = x.parse().unwrap_or_else(|_| panic!("Invalid x coordinate: {}", x));
            let y: i32 = y.parse().unwrap_or_else(|_| panic!("Invalid y coordinate: {}", y));
            values.insert(item, (x, y));
            calculated_items.push(item);
        } else if tail.starts_with("between ") {
            let others = tail.strip_prefix("between ").unwrap();
            let (a, b) = others.split_once(" and ").unwrap_or_else(|| panic!("Invalid between statement: {}", others));
            // println!("others: {} {}", a,b);
            if let Some((x0, y0)) = values.get(item) {
                let (known, unknown) = if values.contains_key(a) {
                    (a, b)
                } else {
                    (b, a)
                };
                let (x1, y1) = values.get(known).unwrap_or_else(|| panic!("known not set: {}", known));
                let x = 2 * x0 - x1;
                let y = 2 * y0 - y1;
                values.insert(unknown, (x, y));
                calculated_items.push(unknown);
            } else {
                let (ax, ay) = values.get(a).unwrap_or_else(|| panic!("a not set: {}", a));
                let (bx, by) = values.get(b).unwrap_or_else(|| panic!("b not set: {}", b));
                let x = (ax + bx) / 2;
                let y = (ay + by) / 2;
                values.insert(item, (x, y));
                calculated_items.push(item);
            }
        } else {
            let (coords, other) = tail.split_once(" from ").unwrap_or_else(|| panic!("Invalid from statement: {}", tail));
            let (dx, dy) = coords.split_once(",").unwrap_or_else(|| panic!("Invalid at statement: {}", coords));
            let dx: i32 = dx.parse().unwrap_or_else(|_| panic!("Invalid dx coordinate: {}", dx));
            let dy: i32 = dy.parse().unwrap_or_else(|_| panic!("Invalid dy coordinate: {}", dy));
            if let Some((x, y)) = values.get(other) {
                let x = x + dx;
                let y = y + dy;
                values.insert(item, (x, y));
                calculated_items.push(item);
            } else if let Some((x, y)) = values.get(item) {
                let x = x - dx;
                let y = y - dy;
                values.insert(other, (x, y));
                calculated_items.push(other);
            } else {
                panic!("item or other not set: {:?} {:?}", item, other);
            }
        }

        for item in calculated_items {
            if let Some(dependants) = dependant.get(item) {
                for dependant in dependants {
                    let count = dependencies_count.get_mut(dependant).unwrap();
                    *count -= 1;
                    if *count == 1 {
                        queue.push(dependant);
                    }
                }
            }
        }
    }
    // print!("values: {:?}\n", values);
    *values.get("SHOVEL").unwrap()
}


fn solve_2(_input: &str) -> u32 { 0 }

fn main() {
    let timer = Instant::now();

    println!("Day 07");

    let file_contents: &str = include_str!("../../input/day_07.txt");

    print!("1: ");
    println!("{:?}", solve_1(file_contents));

    print!("2: ");
    println!("{}", solve_2(file_contents));

    println!("t = {:?}", timer.elapsed());
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solve_1() {
        const FIXTURES: [(&str, (i32,i32)); 1] = [
            (r#"A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
"#, (10185,13797)),
        ];

        for (input, expected) in FIXTURES {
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
