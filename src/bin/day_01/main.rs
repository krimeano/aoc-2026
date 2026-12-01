use std::collections::HashMap;
use std::collections::BinaryHeap;

fn solve_1(input: &str) -> i32 {
    let mut count_ids: HashMap<i32, u32> = HashMap::new();

    for line in input.lines() {
        if !line.is_empty() {
            let id: i32 = line.parse().unwrap();
            *count_ids.entry(id).or_insert(0) += 1;
        }
    }

    let mut heap = BinaryHeap::from(
        count_ids
            .into_iter()
            .map(|(id, count)| (count, id))
            .collect::<Vec<_>>(),
    );
    let mut result = 1;
    result *=  heap.pop().unwrap().1;
    result *=  heap.pop().unwrap().1;
    result *=  heap.pop().unwrap().1;

    result
}

fn solve_2(_input: &str) -> i32 {
    0
}
fn main() {
    println!("Day 01");

    let file_contents: &str = include_str!("../../../input/day_01.txt");

    print!("1: ");
    println!("{}", solve_1(file_contents));

    print!("2: ");
    println!("{}", solve_2(file_contents));
}



#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = r#"
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
"#;
    #[test]
    fn test_solve_1() {
        assert_eq!(solve_1(FIXTURE), 186276);
    }
}
