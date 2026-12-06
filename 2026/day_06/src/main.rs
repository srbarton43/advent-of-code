use std::fs::read_to_string;

use day_06::{part1, part2};

fn main() {
    println!("Testing part 1");
    let input = read_to_string("input.txt").unwrap();
    let sol = part1(&input).unwrap();
    println!("The output for Part 1 is: {sol}");

    println!("Testing part 2");
    let id1 = (47,30);
    let id2 = (29,59);
    let id3 = (56,35);
    let target = 2026;
    let sol = part2(&input, id1, id2, id3, target).unwrap();
    println!("The output for Part 2 is: {sol}");
}
