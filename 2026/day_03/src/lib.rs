use std::collections::HashSet;

use nom::{
    IResult, Parser,
    branch::alt,
    character::complete,
    multi::{many1, separated_list1},
};

#[derive(Debug, PartialEq, Clone, Copy)]
enum Square {
    Tree,
    Ground,
}

fn parse_input(_input: &str) -> IResult<&str, Vec<Vec<Square>>> {
    separated_list1(
        complete::newline,
        many1(
            alt((complete::char('#'), complete::char('.'))).map(|ch| match ch {
                '#' => Square::Tree,
                '.' => Square::Ground,
                _ => panic!("not possible"),
            }),
        ),
    )
    .parse(_input)
}

fn count_trees(grid: Vec<Vec<Square>>, allow_diamonds: bool) -> usize {
    let mut trees = 0;
    let mut seen: HashSet<[(isize, isize); 4]> = HashSet::new();
    for (i, row) in grid.iter().enumerate() {
        for (j, tile) in row.iter().enumerate() {
            if *tile == Square::Tree {
                trees += check_squares(&grid, (i, j), allow_diamonds, &mut seen);
            }
        }
    }
    trees
}

fn check_squares(
    grid: &Vec<Vec<Square>>,
    position: (usize, usize),
    allow_diamonds: bool,
    seen: &mut HashSet<[(isize, isize); 4]>,
) -> usize {
    if allow_diamonds {
        return (1..grid[0].len() - position.1)
            .map(|dc| {
                ((-(position.0 as isize))..(grid.len() as isize - position.1 as isize))
                    .filter(|dr| {
                        check_diamond(
                            grid,
                            (position.0 as isize, position.1 as isize),
                            (*dr, dc as isize),
                            seen,
                        )
                    })
                    .inspect(|dr| {
                        eprintln!("HIT: pos={position:?}, dr={dr}, dc={dc}");
                    })
                    .count()
            })
            .sum();
    }
    (1..grid[0].len())
        .filter(|l| check_square(grid, position, *l))
        .count()
}

fn check_square(grid: &Vec<Vec<Square>>, position: (usize, usize), len: usize) -> bool {
    let (i, j) = position;
    i + len < grid.len()
        && j + len < grid[0].len()
        && grid[i + len][j] == Square::Tree
        && grid[i][j + len] == Square::Tree
        && grid[i + len][j + len] == Square::Tree
}

pub fn part1(input: &str) -> Result<usize, nom::Err<nom::error::Error<&str>>> {
    let (_, grid) = parse_input(input)?;

    Ok(count_trees(grid, false))
}

fn check_diamond(
    grid: &Vec<Vec<Square>>,
    position: (isize, isize),
    deltas: (isize, isize),
    seen: &mut HashSet<[(isize, isize); 4]>,
) -> bool {
    let (i, j) = position;
    let (dr, dc) = deltas;
    //dbg!(position, deltas);

    let mut four_points = [
        (i, j),
        (i + dr, j + dc),
        (i + dc, j - dr),
        (i + dc + dr, j - dr + dc),
    ];
    four_points.sort_unstable();

    //dbg!(&seen);

    j + dc < grid[0].len() as isize
        && i + dr >= 0
        && i + dr < grid.len() as isize
        && i + dc < grid.len() as isize
        && i + dr + dc < grid.len() as isize
        && j - dr >= 0
        && j + dc - dr < grid[0].len() as isize
        && grid[(i + dr) as usize][(j + dc) as usize] == Square::Tree
        && grid[(i + dc) as usize][(j - dr) as usize] == Square::Tree
        && grid[(i + dr + dc) as usize][(j + dc - dr) as usize] == Square::Tree
        && seen.insert(four_points)
}

pub fn part2(input: &str) -> Result<usize, nom::Err<nom::error::Error<&str>>> {
    let (_, grid) = parse_input(input)?;

    Ok(count_trees(grid, true))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EX_INPUT: &str = r"#####
#####
#####
#####
#####";

    #[test]
    fn part1_ex() {
        dbg!(EX_INPUT);
        assert_eq!(part1(EX_INPUT), Ok(30));
    }

    const EX_INPUT1: &str = r"..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";

    #[test]
    fn part2_ex() {
        assert_eq!(part2(EX_INPUT1), Ok(6));
    }
}
