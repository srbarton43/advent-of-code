use std::{collections::HashSet, fmt::format};

use nom::{
    branch::alt, bytes::complete::tag, character::complete::{self, char, usize}, combinator::all_consuming, multi::{many1, separated_list1}, IResult, Parser
};

#[derive(Debug, PartialEq, Clone, Copy)]
enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Oct,
    Bksp
}

fn parse_button(_input: &str) -> IResult<&str, Button> {
    alt((
        (complete::usize, tag("->"), complete::usize).map(|(x, _, y)| Button::Replace(x, y)),
        (complete::char('*'), complete::usize).map(|(_, x)| Button::Multiply(x)),
        (complete::char('/'), complete::usize).map(|(_, x)| Button::Divide(x)),
        complete::usize.map(|x| Button::Append(x)),
        tag("oct").map(|_| Button::Oct),
        tag("bksp").map(|_| Button::Bksp)
    ))
    .parse(_input)
}
fn parse_input(_input: &str) -> IResult<&str, Vec<Button>> {
    separated_list1(
        complete::space1,
        (char('['), parse_button, char(']')).map(|(_, button, _)| button),
    )
    .parse(_input)
}

fn crunch(buttons: &Vec<Button>, i: isize, j: isize, k: isize) -> usize {
    let mut total = 0;
    if i != -1 {
        total = press(buttons[i as usize], total);
    }
    if j != -1 {
        total = press(buttons[j as usize], total);
    }
    if k != -1 {
        total = press(buttons[k as usize], total);
    }
    total
}

fn press(button: Button, current_val: usize) -> usize {
    match button {
        Button::Append(val) => format!("{current_val}{val}").parse().unwrap(),
        Button::Multiply(val) => current_val * val,
        Button::Divide(val) => current_val / val,
        Button::Replace(a, b) => current_val.to_string().replace(&a.to_string(), &b.to_string()).parse().unwrap(),
        Button::Oct => format!("{current_val:o}").parse().unwrap(),
        Button::Bksp => current_val / 10,
    }
}

pub fn part1(input: &str) -> Result<usize, nom::Err<nom::error::Error<&str>>> {
    let (_, buttons) = parse_input(input)?;
    dbg!(&buttons);

    let mut reached: HashSet<usize> = HashSet::new();
    for i in -1..buttons.len() as isize {
        for j in -1..buttons.len() as isize {
            for k in -1..buttons.len() as isize {
                reached.insert(crunch(&buttons, i, j, k));
            }
        }
    }

    Ok(reached.into_iter().sum())
}

pub fn part2(input: &str) -> Result<usize, nom::Err<nom::error::Error<&str>>> {
    let (_, buttons) = parse_input(input)?;
    let mut reached: HashSet<usize> = HashSet::new();
    let mut stack = vec![0];
    while !stack.is_empty() {
        let current_val = stack.pop().unwrap();
        reached.insert(current_val);
        for button in &buttons {
            let new_value = press(*button, current_val);
            if new_value < 10000 && reached.insert(new_value) {
                stack.push(new_value);
            }
        }
    }

    Ok(reached.into_iter().sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EX_INPUT: &str = r"[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn part1_ex() {
        dbg!(EX_INPUT);
        assert_eq!(part1(EX_INPUT), Ok(4268));
    }

    #[test]
    fn part2_ex() {
        assert_eq!(part2(EX_INPUT), Ok(35332647));
    }
}
