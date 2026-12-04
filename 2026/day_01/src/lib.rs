use std::collections::HashMap;

use nom::{character::complete, multi::{separated_list1}, IResult, Parser};

fn parse_input(_input: &str) -> IResult<&str, Vec<usize>> {
    separated_list1(complete::newline, complete::usize).parse(_input)
}

fn construct_counts(num_list: &Vec<usize>) -> HashMap<usize, usize> {
    let mut counts: HashMap<usize, usize> = HashMap::new();
    
    for num in num_list {
        counts.entry(*num).and_modify(|x| *x += 1).or_insert(1);
    }
    
    counts
}

fn sort_by_counts(counts: &HashMap<usize, usize>) -> Vec<usize> {
    let mut keys: Vec<usize> = counts.keys().copied().collect();
    keys.sort_unstable_by_key(|n| counts[n]);
    keys
}

pub fn part1(input: &str) -> Result<usize, nom::Err<nom::error::Error<&str>>> {
    let (_, num_list) = parse_input(input)?;
    
    let counts = construct_counts(&num_list);

    let sorted = sort_by_counts(&counts);

    Ok(sorted.iter().rev().take(3).product())
}

pub fn part2(input: &str) -> Result<usize, nom::Err<nom::error::Error<&str>>> {
    let (_, num_list) = parse_input(input)?;
    
    let counts = construct_counts(&num_list);

    let sorted = sort_by_counts(&counts);

    Ok(sorted.iter().take(3).product())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EX_INPUT: &str = r"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn part1_ex() {
        dbg!(EX_INPUT);
        assert_eq!(part1(EX_INPUT), Ok(186276));
    }

    #[test]
    fn part2_ex() {
        assert_eq!(part2(EX_INPUT), Ok(193050));
    }
}
