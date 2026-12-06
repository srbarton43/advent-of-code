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
    let (_, (grid, width)) = generate_grid(&maps);

    Ok(*grid.get(&(width/2, width/2)).unwrap())
}

fn delta(a: (usize, usize), b: (isize, isize)) -> (isize, isize) {
    (b.0 - a.0 as isize, b.1 - a.1 as isize)
}

fn generate_grid(
    maps: &Vec<(usize, Vec<usize>)>,
) -> (
    HashMap<usize, (usize, usize)>,
    (HashMap<(usize, usize), usize>, usize)
) {
    let mut map: HashMap<usize, HashSet<usize>> = HashMap::new();
    for (x, l) in maps {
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

    let corners: Vec<_> = map
        .iter()
        .filter(|(_, v)| v.len() == 2)
        .map(|(k, _)| k)
        .collect();
    let edges: HashSet<usize> = map
        .iter()
        .filter(|(_, v)| v.len() == 3)
        .map(|(k, _)| *k)
        .collect();

    let mut grid: HashMap<(usize, usize), usize> = HashMap::new();
    let mut ids: HashMap<usize, (usize, usize)> = HashMap::new();

    let mut cur = *corners[0];
    let mut r = 0;
    let mut c = 0;
    grid.insert((r, c), cur);
    ids.insert(cur, (r, c));
    c += 1;
    let mut next = *map
        .get(&cur)
        .and_then(|neighbors| {
            neighbors
                .iter()
                .find(|k| !ids.contains_key(*k) && (edges.contains(k) || corners.contains(&k)))
        })
        .expect("expected valid next node");
    while !corners.contains(&&next) {
        cur = next;
        grid.insert((r, c), cur);
        ids.insert(cur, (r, c));
        next = *map
            .get(&cur)
            .and_then(|neighbors| {
                neighbors
                    .iter()
                    .find(|k| !ids.contains_key(*k) && (edges.contains(k) || corners.contains(&k)))
            })
            .expect("expected valid next node");
        c += 1;
    }
    let width = c + 1;
    cur = next;
    grid.insert((r, c), cur);
    ids.insert(cur, (r, c));
    // first row done
    loop {
        // next row starting
        r += 1;
        c = 0;
        let prev_row = grid.get(&(r - 1, c)).unwrap();
        // gets first entry of next row
        cur = map
            .get(&prev_row)
            .and_then(|neighbors| {
                let prev_node = grid.get(&(r - 1, 0))?;
                let prev_neighbors = map.get(prev_node)?;

                neighbors
                    .iter()
                    .copied()
                    .find(|k| !ids.contains_key(k) && prev_neighbors.contains(k))
            })
            .expect("expected a valid next node");
        grid.insert((r, c), cur);
        ids.insert(cur, (r, c));
        for j in 1..width {
            let next = map
                .get(&cur)
                .and_then(|neighbors| {
                    let prev_node = grid.get(&(r - 1, j))?;
                    let prev_neighbors = map.get(prev_node)?;

                    neighbors
                        .iter()
                        .copied()
                        .find(|k| !ids.contains_key(k) && prev_neighbors.contains(k))
                })
                .expect("expected a valid next node");
            cur = next;
            grid.insert((r, j), cur);
            ids.insert(cur, (r, j));
        }

        if corners.contains(&&cur) {
            break;
        }
    }
    (ids, (grid, width))
}

pub fn part2(
    input: &str,
    id1: (isize, isize),
    id2: (isize, isize),
    id3: (isize, isize),
    target: usize,
) -> Result<String, nom::Err<nom::error::Error<&str>>> {
    let (_, maps) = parse_input(input)?;

    loop {
        let (ids, _) = generate_grid(&maps);

        let deltas = (
            delta(ids[&1], id1),
            delta(ids[&2], id2),
            delta(ids[&3], id3),
        );

        if deltas.0 == deltas.1 && deltas.1 == deltas.2 {
            let (x, y) = ids[&target];
            let (r, c) = (x as isize + deltas.0.0, y as isize + deltas.0.1);
            let s = format!("{r},{c}").to_string();
            return Ok(s);
        }
    }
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

    const ID1: (isize, isize) = (11, 20);
    const ID2: (isize, isize) = (10, 22);
    const ID3: (isize, isize) = (12, 20);
    const TARGET: usize = 7;

    #[test]
    fn part2_ex() {
        assert_eq!(
            part2(EX_INPUT, ID1, ID2, ID3, TARGET),
            Ok("12,22".to_string())
        );
    }
}
