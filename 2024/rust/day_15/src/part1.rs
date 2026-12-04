use miette::miette;

use nom::{
    character::complete::{line_ending, one_of},
    combinator::map,
    multi::{many1, many_till},
    IResult,
};

#[derive(PartialEq, Debug, Clone)]
enum Move {
    Left,
    Right,
    Up,
    Down,
}

#[derive(PartialEq, Debug, Clone)]
enum Square {
    Wall,
    Box,
    Robot,
    Empty,
}

pub fn process(_input: &str) -> miette::Result<String> {
    let (_input, mut squares) =
        parse_squares(_input).map_err(|e| miette!("Parsing squares failed: {e}"))?;
    let (_input, moves) = parse_moves(_input).map_err(|e| miette!("Parsing moves failed: {e}"))?;

    for direction in moves {
        make_move(&mut squares, direction);
    }

    Ok("0".to_string())
}

fn make_move(squares: &mut Vec<Square>, direction: Move) -> () {
    match direction {
        Move::Left =>
    }
}

fn parse_moves(input: &str) -> IResult<&str, Vec<Move>> {
    let (input, moves) = many1(parse_move)(input)?;
    Ok((input, moves))
}

fn parse_move(input: &str) -> IResult<&str, Move> {
    let (input, mv) = map(one_of("<>^v"), |ch| match ch {
        '<' => Move::Left,
        '>' => Move::Right,
        '^' => Move::Up,
        'v' => Move::Down,
        _ => unreachable!(),
    })(input)?;
    Ok((input, mv))
}

fn parse_squares(input: &str) -> IResult<&str, Vec<Vec<Square>>> {
    let (input, (squares, _)) = many_till(parse_row, line_ending)(input)?;
    Ok((input, squares))
}

fn parse_row(input: &str) -> IResult<&str, Vec<Square>> {
    let (input, (row, _)) = many_till(parse_square, line_ending)(input)?;
    Ok((input, row))
}

fn parse_square(input: &str) -> IResult<&str, Square> {
  let (input, pos) = position(input)?;
  let (input, square) = map(one_of("#.O@"), |ch| match ch {
        '#' => Square::Wall,
        'O' => Square::Box,
        '@' => Square::Robot,
        '.' => Square::Empty,
        _ => unreachable!(),
    })(input)?;
    Ok((input, square))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "########
#..O.O.#
##@.O..#
#...O..#
#.#.O..#
#...O..#
#......#
########

<^^>>>vv<v>>v<<";
        assert_eq!("2028", process(input)?);
        Ok(())
    }
}
