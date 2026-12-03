use nom::{
    IResult, Parser,
    branch::alt,
    character::complete,
    multi::{many1, separated_list1},
};

#[derive(Debug)]
#[derive(PartialEq)]
#[derive(Clone, Copy)]
enum Square {
    Tree,
    Ground,
}

fn parse_input(_input: &str) -> IResult<&str, Vec<Vec<Square>>> {
    separated_list1(
        complete::newline,
        many1(alt((complete::char('#'), complete::char('.'))).map(|ch| match ch {
            '#' => Square::Tree,
            '.' => Square::Ground,
            _   => panic!("not possible")
        })),
    )
    .parse(_input)
}

fn count_trees(grid: Vec<Vec<Square>>) -> usize {
    let mut trees = 0;
    for (i, row) in grid.iter().enumerate() {
        for (j, tile) in row.iter().enumerate() {
            if *tile == Square::Tree {
                trees += check_squares(&grid, (i, j));
            }
        }
    }
    trees
}

fn check_squares(grid: &Vec<Vec<Square>>, position: (usize, usize)) -> usize {
    dbg!(position);
    (1..grid[0].len()).filter(|l| check_square(grid, position, *l)).count()
}

fn check_square(grid: &Vec<Vec<Square>>, position: (usize, usize), len: usize) -> bool {
    let (i, j) = position;
    i + len < grid.len() && j + len < grid[0].len() && grid[i+len][j] == Square::Tree && grid[i][j+len] == Square::Tree && grid[i+len][j+len] == Square::Tree
}

pub fn part1(input: &str) -> Result<usize, nom::Err<nom::error::Error<&str>>> {
    let (_, grid) = parse_input(input)?;
    dbg!(&grid);

    Ok(count_trees(grid))

}

pub fn part2(input: &str) -> Result<usize, nom::Err<nom::error::Error<&str>>> {
    todo!()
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

    const EX_INPUT1: &str = r".#...
....#
.....
#....
...#.";
        
    #[test]
    fn part2_ex() {
        assert_eq!(part2(EX_INPUT1), Ok(1));
    }
}
