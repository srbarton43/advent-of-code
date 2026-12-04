use std::collections::HashSet;

use itertools::Itertools;
use nom::{
    IResult, Parser,
    character::complete::{self, none_of},
    multi::{many1, separated_list1},
};

fn parse_input(_input: &str) -> IResult<&str, Vec<Vec<char>>> {
    separated_list1(complete::newline, many1(none_of("\n"))).parse(_input)
}

fn get_min_len(unique_chars: &HashSet<char>, barcode: &Vec<char>) -> usize {
    let unique_chars: Vec<char> = unique_chars.iter().copied().collect();
    for len in unique_chars.len()..=barcode.len() {
        let seqs: Vec<Vec<char>> = std::iter::repeat_n(unique_chars.iter().copied(), len)
            .multi_cartesian_product()
            .filter(|v| unique_chars.iter().all(|c| v.contains(c)))
            .collect();
        for seq in seqs {
            if check_pattern(&seq, barcode) {
                return len;
            }
        }
    }
    barcode.len()
}

fn check_pattern(pattern: &Vec<char>, barcode: &Vec<char>) -> bool {
    pattern
        .iter()
        .cycle()
        .take(barcode.len())
        .zip(barcode)
        .all(|(a, b)| *b == '?' || a == b)
}

pub fn part1(input: &str) -> Result<usize, nom::Err<nom::error::Error<&str>>> {
    let (_, barcodes) = parse_input(input)?;
    let mut total_len = 0;
    for barcode in &barcodes {
        let unique_chars: HashSet<char> =
            barcode.iter().filter(|ch| **ch != '?').copied().collect();
        if unique_chars.is_empty() {
            total_len += 1;
        } else {
            total_len += get_min_len(&unique_chars, barcode);
        }
    }

    Ok(total_len)
}

pub fn part2(input: &str) -> Result<usize, nom::Err<nom::error::Error<&str>>> {
    let (_, barcodes) = parse_input(input)?;

    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EX_INPUT: &str = r"rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    #[test]
    fn part1_ex() {
        dbg!(EX_INPUT);
        assert_eq!(part1(EX_INPUT), Ok(16));
    }

    #[test]
    fn part2_ex() {
        assert_eq!(part2(EX_INPUT), Ok(6));
    }
}
