use std::collections::{HashMap, HashSet};

use itertools::Itertools;
use nom::{
    IResult, Parser,
    character::complete::{self},
    multi::separated_list1,
};

fn parse_input(_input: &str) -> IResult<&str, Vec<(usize, Vec<usize>)>> {
    separated_list1(
        complete::newline,
        (
            complete::usize,
            complete::char('-'),
            separated_list1(complete::char(','), complete::usize),
        )
            .map(|(x, _, y)| (x, y)),
    )
    .parse(_input)
}

fn shortest_path(map: &HashMap<usize, HashSet<usize>>, a: usize, b: usize) -> usize {
    let mut visited: HashSet<usize> = HashSet::new();
    let mut to_visit = vec![a];
    let mut depth = 0;
    loop {
        depth += 1;
        let mut neighbors: Vec<usize> = vec![];
        for node in &to_visit {
            if *node == b {
                return depth;
            }
            if visited.insert(*node) {
                neighbors.extend(map.get(node).unwrap().iter())
            }
        }
        to_visit = neighbors;
    }
}

pub fn part1(input: &str) -> Result<usize, nom::Err<nom::error::Error<&str>>> {
    let (_, maps) = parse_input(input)?;
    let mut map: HashMap<usize, HashSet<usize>> = HashMap::new();
    for (x, l) in &maps {
        map.insert(*x, HashSet::new());
        for y in l {
            map.get_mut(x).unwrap().insert(*y);
        }
    }
    let edges: Vec<(usize, usize)> = map
        .iter()
        .flat_map(|(k, s)| s.iter().map(move |v| (*k, *v)))
        .collect();
    for (k, v) in &edges {
        map.entry(*v).or_default().insert(*k);
    }
    let corners: Vec<_> = map.iter().filter(|(k, v)| v.len() == 2).collect();
    let middle: Vec<_> = map.iter().filter(|(k, v)| v.len() == 4).collect();
    for id in middle.iter().map(|(k, v)| k) {
        if corners
            .iter()
            .map(|(k, v)| shortest_path(&map, **k, **id))
            .all_equal() {
                return Ok(**id);
        }
    }
    Ok(69)
}

pub fn part2(input: &str) -> Result<usize, nom::Err<nom::error::Error<&str>>> {
    let (_, buttons) = parse_input(input)?;
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EX_INPUT: &str = r"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn part1_ex() {
        dbg!(EX_INPUT);
        assert_eq!(part1(EX_INPUT), Ok(6));
    }

    #[test]
    fn part2_ex() {
        assert_eq!(part2(EX_INPUT), Ok(35332647));
    }
}
