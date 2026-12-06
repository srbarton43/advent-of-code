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
            .all_equal()
        {
            return Ok(**id);
        }
    }
    Ok(69)
}

fn delta(a: (usize, usize), b: (isize, isize)) -> (isize, isize) {
    (b.0 - a.0 as isize, b.1 - a.1 as isize)
}

pub fn part2(input: &str) -> Result<usize, nom::Err<nom::error::Error<&str>>> {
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
    let middle: HashSet<usize> = map
        .iter()
        .filter(|(_, v)| v.len() == 4)
        .map(|(k, _)| *k)
        .collect();

    let mut visited: HashSet<usize> = HashSet::new();
    let mut grid: HashMap<(usize, usize), usize> = HashMap::new();
    let mut ids: HashMap<usize, (usize, usize)> = HashMap::new();

    let mut cur = *corners[0];
    let mut r = 0;
    let mut c = 0;
    grid.insert((r, c), cur);
    ids.insert(cur, (r, c));
    let start = cur;
    print!("{cur}--");
    visited.insert(cur);
    c += 1;
    let mut next = map
        .get(&cur)
        .unwrap()
        .iter()
        .filter(|k| edges.contains(k))
        .map(|x| *x)
        .collect::<Vec<usize>>()[0];
    while !corners.contains(&&next) {
        cur = next;
        print!("{cur}--");
        grid.insert((r, c), cur);
        ids.insert(cur, (r, c));
        visited.insert(cur);
        next = map
            .get(&cur)
            .unwrap()
            .iter()
            .filter(|k| !visited.contains(*k) && (edges.contains(k) || corners.contains(k)))
            .map(|x| *x)
            .collect::<Vec<usize>>()[0];
        c += 1;
    }
    let width = c+1;
    cur = next;
    grid.insert((r, c), cur);
    ids.insert(cur, (r, c));
    println!("{cur}");
    // first row done
    loop {
        for _ in 0..width {print!("|  ");}
        println!();
        //println!("|  |  |");
        // next row starting
        r += 1;
        c = 0;
        let prev_row = grid.get(&(r - 1, c)).unwrap();
        cur = map
            .get(&prev_row)
            .unwrap()
            .iter()
            .filter(|k| !ids.contains_key(*k))
            .map(|x| *x)
            .collect::<Vec<usize>>()[0];
        print!("{cur}--");
        grid.insert((r, c), cur);
        ids.insert(cur, (r, c));
        for j in 1..width {
            //dbg!(grid.get(&(r-1, j)).unwrap());
            next = map
                .get(&cur)
                .unwrap()
                .iter() // iter over neighbors
                .filter(|k| {
                    !ids.contains_key(*k) &&
                        map.get(grid.get(&(r - 1, j)).unwrap()).unwrap().contains(k)
                })
                .map(|x| *x)
                .collect::<Vec<usize>>()[0];
            cur = next;
            print!("{cur}--");
            grid.insert((r, j), cur);
            ids.insert(cur, (r, j));
        }

        println!();
        if corners.contains(&&cur) {
            break;
        }
    }
    println!();
    
    //dbg!(&grid);

    let id1 = (47,30);//(11,20);
    let id2 = (29,59);//(10,22);
    let id3 = (56,35);//(12,20);
    dbg!(&ids[&1], &ids[&2], &ids[&3]);
    let deltas = dbg!((delta(ids[&1], id1), delta(ids[&2], id2), delta(ids[&3], id3)));

    if deltas.0 == deltas.1 && deltas.1 == deltas.2 {
        let (x,y) = dbg!(ids[&2026]);
        let id2026 = (x as isize + deltas.0.0, y as isize + deltas.0.1);
        dbg!(id2026);
        //let (x,y) = dbg!(ids[&7]);
        //let id7 = (x as isize + deltas.0.0, y as isize + deltas.0.1);
        //dbg!(id7);
    }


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
