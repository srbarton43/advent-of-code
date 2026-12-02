use nom::{IResult, Parser, character::complete::none_of, multi::many1};

#[repr(usize)]
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Color {
    R = 0,
    O = 1,
    Y = 2,
    G = 3,
    B = 4,
    V = 5,
}

fn parse_input(_input: &str) -> IResult<&str, Vec<Color>> {
    many1(none_of("\r\n").map(|ch| match ch {
        'r' => Color::R,
        'o' => Color::O,
        'y' => Color::Y,
        'g' => Color::G,
        'b' => Color::B,
        'v' => Color::V,
        _ => panic!("unrecognized char in input {ch}"),
    }))
    .parse(_input)
}

fn update_distance(location: usize, instruction: Color, total_distance: usize) -> (usize, usize) {
    let new_loc = instruction as usize;
    let dist = if new_loc <= location {
        6 - location + new_loc
    } else {
        new_loc - location
    };
    dbg!(location, instruction, new_loc, dist);
    (new_loc, total_distance + dist)
}

pub fn part1(input: &str) -> Result<usize, nom::Err<nom::error::Error<&str>>> {
    let (_, instructions) = parse_input(input)?;
    let (_, distance) = instructions
        .iter()
        .fold((0, 0), |(location, distance), instr| {
            update_distance(location, *instr, distance)
        });
    Ok(distance)
}

pub fn part2(input: &str) -> Result<usize, nom::Err<nom::error::Error<&str>>> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EX_INPUT: &str = r"obbvb";
    const EX_INPUT_1: &str = r"roygbv";
    const EX_INPUT_2: &str = r"vbgyor";
    const EX_INPUT_3: &str = r"vvvvvv";

    #[test]
    fn part1_ex() {
        dbg!(EX_INPUT);
        assert_eq!(part1(EX_INPUT), Ok(16));
        dbg!(EX_INPUT_1);
        assert_eq!(part1(EX_INPUT_1), Ok(11));
        dbg!(EX_INPUT_2);
        assert_eq!(part1(EX_INPUT_2), Ok(30));
        dbg!(EX_INPUT_3);
        assert_eq!(part1(EX_INPUT_3), Ok(35));
    }

    #[test]
    fn part2_ex() {
        //assert_eq!(part2(EX_INPUT), Ok(193050));
    }
}
