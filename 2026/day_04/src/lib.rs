use std::{char, collections::HashSet};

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
        dbg!(len);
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

fn get_len(barcode: &Vec<char>) -> usize {
    let enumerated: Vec<_> = barcode.iter().enumerate().collect();
    for len in 1..barcode.len() {
        let mut all_valid = true;
        for i in 0..len {
            let chunk: Vec<_> = enumerated.iter().filter(|(x, _)| x % len == i).map(|(_, ch)| **ch).collect();
            let uniq: HashSet<char> = 
                chunk.iter().filter(|ch| **ch != '?').copied().collect();
            if uniq.len() > 1 {
                all_valid = false;
                break;
            }
        }
        if all_valid {
            return len;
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
        total_len += get_len(barcode);
    }

    Ok(total_len)
}

pub fn part2(input: &str) -> Result<usize, nom::Err<nom::error::Error<&str>>> {
    let (_, barcodes) = parse_input(input)?;
    let barcode: Vec<char> = barcodes.into_iter().concat();
    Ok(get_len(&barcode))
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
    
    const EX_INPUT1: &str = r"rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

    #[test]
    fn part2_ex() {
        assert_eq!(part2(EX_INPUT1), Ok(16));
    }
}
