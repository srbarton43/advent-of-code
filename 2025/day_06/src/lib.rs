use nom::{
    IResult, Parser,
    branch::alt,
    character::complete::{self, char, line_ending, newline, space1},
    multi::separated_list1,
};

pub fn part1(input: &str) -> Result<u64, nom::Err<nom::error::Error<&str>>> {
    let (_input, (rows, ops)) = parse_input(input)?;
    todo!()
}

pub fn part2(input: &str) -> Result<u64, nom::Err<nom::error::Error<&str>>> {
    let (_input, (rows, ops)) = parse_input(input)?;
    todo!()
}

enum Op {
    ADD,
    MULT,
}

fn parse_input(_input: &str) -> IResult<&str, (Vec<Vec<u16>>, Vec<Op>)> {
    let lines: Vec<&str> = _input.lines().collect();
    let last_line = lines[lines.len() - 1];
    let (_, ops) = separated_list1(space1, op).parse(last_line)?;
    let rows = lines[..lines.len() - 1].iter().map(|&line| {
        separated_list1(space1::<&str, nom::error::Error<&str>>, complete::u16).parse(line)
    });
    todo!()
}

fn op(_input: &str) -> IResult<&str, Op> {
    alt((char('+').map(|_| Op::ADD), char('*').map(|_| Op::MULT))).parse(_input)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EX_INP: &str = r"123 328  51 64
 45 64  387 23
  6 98  215 314
*   +   *   +  ";

    #[test]
    fn part1_ex() {
        assert_eq!(part1(EX_INP), Ok(4277556));
    }
}
