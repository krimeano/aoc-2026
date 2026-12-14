use std::time::Instant;
use std::collections::{HashMap, HashSet};


fn solve_1(input: &str) -> u32 {
    let (grid, _coordinates) = untangle_grid(input);
    let center = grid.len() / 2;
    grid[center][center]
}

fn solve_2(input: &str) -> usize {
    println!("");
    let (_grid, coordinates) = untangle_grid(input);

    let a0 =(47, 30);
    let a = coordinates.get(&1).unwrap();

    let b0 =(29, 59);
    let b = coordinates.get(&2).unwrap();

    let c0 =(56, 35);
    let c = coordinates.get(&3).unwrap();

    let d = coordinates.get(&2026).unwrap();

    let ab = (b.0 as isize - a.0 as isize, b.1 as isize - a.1 as isize);
    let a0b0 = (b0.0 as isize - a0.0 as isize, b0.1 as isize - a0.1 as isize);
    let ac = (c.0 as isize - a.0 as isize, c.1 as isize - a.1 as isize);
    let a0c0 = (c0.0 as isize - a0.0 as isize, c0.1 as isize - a0.1 as isize);
    let ad = (d.0 as isize - a.0 as isize, d.1 as isize - a.1 as isize);
    println!("a = {:?}", a);
    println!("b = {:?}", b);
    println!("ab = {:?}", ab);
    println!("a0b0 = {:?}", a0b0);
    println!("c = {:?}", c);
    println!("ac = {:?}", ac);
    println!("a0c0 = {:?}", a0c0);
    println!("d = {:?}", d);
    println!("ad = {:?}", ad);
    0
}

fn untangle_grid(input: &str) -> (Vec<Vec<u32>>, HashMap<u32, (usize, usize)>) {
    let mut neighbor_nodes: HashMap<u32, HashSet<u32>> = HashMap::new();
    for line in input.lines() {
        let parts = line.split('-').collect::<Vec<&str>>();
        let x: u32 = parts[0].parse().unwrap();
        let yy: Vec<u32> = parts[1].split(',').map(|x| x.parse().unwrap()).collect::<Vec<u32>>();
        for y in yy.iter() {
            neighbor_nodes.entry(x).or_insert_with(HashSet::new).insert(*y);
            neighbor_nodes.entry(*y).or_insert_with(HashSet::new).insert(x);
        }
    }
    let mut starting_node: u32 = 0;
    let mut coordinates: HashMap<u32, (usize, usize)> = HashMap::new();

    for (x, yy) in neighbor_nodes.iter() {
        if yy.len() == 2 {
            starting_node = *x;
            break;
        }
    }

    let size = (neighbor_nodes.len() as f64).sqrt() as usize;
    let mut grid: Vec<Vec<u32>> = vec![vec![0; size]; size];

    grid[0][0] = starting_node;

    let yy = neighbor_nodes.get(&starting_node).unwrap();

    let nn_starting = get_neighbors_front(0, 0, size);

    let mut wave: HashSet<(usize, usize)> = HashSet::new();

    coordinates.insert(starting_node, (0, 0));
    for (jy, y) in yy.iter().enumerate() {
        let (ix0, jy0) = nn_starting[jy];
        grid[ix0][jy0] = *y;
        coordinates.insert(*y, (ix0, jy0));
        for n in get_neighbors_front(ix0, jy0, size) {
            wave.insert(n);
        }
    }

    while wave.len() > 0 {
        let mut items = wave.iter().cloned().collect::<Vec<(usize, usize)>>();
        items.sort_by(|a, b| (a.0*a.0 + a.1*a.1).cmp(&(b.0*b.0 + b.1*b.1)));
        wave = HashSet::new();

        for (ix0,jy0) in items {
            let node = get_neighbors_back(ix0, jy0)
                .into_iter()
                .map(|(ix, jy)| neighbor_nodes.get(&grid[ix][jy]).unwrap().clone().into_iter().filter(|y| !coordinates.contains_key(y)).collect::<HashSet<u32>>())
                .reduce(|a, b| a.intersection(&b).cloned().collect::<HashSet<u32>>())
                .unwrap_or(HashSet::new())
                .into_iter()
                .next();
            if let Some(node) = node {
                grid[ix0][jy0] = node;
                coordinates.insert(node, (ix0, jy0));
                for n in get_neighbors_front(ix0, jy0, size) {
                    wave.insert(n);
                }
            }
        }
    }

    (grid, coordinates)
}

fn print_grid(grid: &Vec<Vec<u32>>) {
    println!("grid:\n{}", grid.iter().map(|row| row.iter().map(|x| format!("{:>4}", x)).collect::<Vec<String>>().join(" ")).collect::<Vec<String>>().join("\n"));
}

fn get_neighbors_back(ix: usize, jy: usize) -> Vec<(usize, usize)> {
    let mut neighbors: Vec<(usize, usize)> = Vec::new();
    if ix > 0 {
        neighbors.push((ix - 1, jy));
    }
    if jy > 0 {
        neighbors.push((ix, jy - 1));
    }
    neighbors
}

fn get_neighbors_front(ix: usize, jy: usize, size: usize) -> Vec<(usize, usize)> {
    let mut neighbors: Vec<(usize, usize)> = Vec::new();
    if ix < size - 1 {
        neighbors.push((ix + 1, jy));
    }
    if jy < size - 1 {
        neighbors.push((ix, jy + 1));
    }
    neighbors
}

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
}
