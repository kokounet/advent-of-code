use std::{
    collections::{HashMap, HashSet},
    hash::Hash,
};

use anyhow::Result;
use common::time;

use nom::{
    IResult, Parser,
    branch::alt,
    bytes::tag,
    character::{char, complete::u32, streaming::space0},
    combinator::value,
    multi::separated_list1,
    sequence::delimited,
};

const INPUT: &str = include_str!("../input.txt");

fn main() -> Result<()> {
    let (_, buttons) = time!(parse(INPUT)?);
    println!("{:?}", buttons);
    println!("{}", time!(part1(&buttons)));
    println!("{}", time!(part2(&buttons)));
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Button {
    Num(u32),
    Mul(u32),
    Div(u32),
    Replace(u32, u32),
    Oct,
    Bksp,
}

/// iter the digit from left (high) to rigth (low)
fn iter_digit(num: u32, base: u32) -> impl Iterator<Item = u32> {
    let num_digits = if num == 0 {
        1 // :(
    } else {
        (num as f32).log(base as f32).ceil() as u32
    };
    (0..num_digits)
        .rev()
        .map(move |power| (num / (base.pow(power))) % base)
}

fn compute(state: u32, button: &Button) -> u32 {
    match *button {
        Button::Num(digit) => state * 10 + digit,
        Button::Mul(by) => state * by,
        Button::Div(by) => state / by,
        Button::Replace(from, to) => iter_digit(state, 10)
            .map(|digit| if digit == from { to } else { digit })
            .fold(0, |acc, digit| acc * 10 + digit),
        Button::Oct => iter_digit(state, 8).fold(0, |acc, digit| acc * 10 + digit),
        Button::Bksp => state / 10,
    }
}

fn part1(buttons: &[Button]) -> u32 {
    let mut results = HashSet::new();
    let mut memo = HashSet::new();
    reachable1(0, buttons, 3, &mut memo, &mut results);
    results.iter().sum()
}

fn reachable1(
    state: u32,
    buttons: &[Button],
    depth: u32,
    memo: &mut HashSet<(u32, u32)>,
    results: &mut HashSet<u32>,
) {
    if memo.contains(&(state, depth)) {
        return;
    }
    memo.insert((state, depth));
    for button in buttons {
        let new_state = compute(state, button);
        if depth > 1 {
            reachable1(new_state, buttons, depth - 1, memo, results);
        } else {
            results.insert(new_state);
        }
    }
}

fn part2(buttons: &[Button]) -> u32 {
    let mut results = HashSet::new();
    let mut memo = HashSet::new();
    reachable2(0, buttons, &mut memo, &mut results);
    results.iter().sum()
}

fn reachable2(state: u32, buttons: &[Button], memo: &mut HashSet<u32>, results: &mut HashSet<u32>) {
    if memo.contains(&state) {
        return;
    }
    memo.insert(state);
    results.insert(state);
    for button in buttons {
        let new_state = compute(state, button);
        if new_state > 9999 {
            continue;
        }
        if new_state != state {
            reachable2(new_state, buttons, memo, results);
        }
    }
}

fn parse(input: &str) -> IResult<&str, Vec<Button>> {
    separated_list1(space0, parse_button).parse(input)
}

fn parse_button(input: &str) -> IResult<&str, Button> {
    delimited(
        char('['),
        alt((
            value(Button::Oct, tag("oct")),
            value(Button::Bksp, tag("bksp")),
            parse_div,
            parse_mul,
            parse_replace,
            parse_num,
        )),
        char(']'),
    )
    .parse(input)
}

fn parse_num(input: &str) -> IResult<&str, Button> {
    let (rest, digit) = u32.parse(input)?;
    Ok((rest, Button::Num(digit)))
}

fn parse_mul(input: &str) -> IResult<&str, Button> {
    let (rest, (_, digit)) = (char('*'), u32).parse(input)?;
    Ok((rest, Button::Mul(digit)))
}

fn parse_div(input: &str) -> IResult<&str, Button> {
    let (rest, (_, digit)) = (char('/'), u32).parse(input)?;
    Ok((rest, Button::Div(digit)))
}

fn parse_replace(input: &str) -> IResult<&str, Button> {
    let (rest, (from, _, to)) = (u32, tag("->"), u32).parse(input)?;
    Ok((rest, Button::Replace(from, to)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../example.txt");

    #[test]
    fn test_part1() {
        let (_, parsed) = parse(EXAMPLE).unwrap();
        assert_eq!(part1(&parsed), 4268);
    }

    #[test]
    fn test_part2() {
        let (_, parsed) = parse(EXAMPLE).unwrap();
        assert_eq!(part2(&parsed), 35332647);
    }
}
