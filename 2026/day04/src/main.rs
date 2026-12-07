use std::fmt::Debug;

use anyhow::{Result, bail};
use common::time;

const INPUT: &str = include_str!("../input.txt");

fn main() -> Result<()> {
    let parsed = time!(parse(INPUT)?);
    println!("{}", time!(part1(&parsed)));
    println!("{}", time!(part2(parsed)));
    Ok(())
}

#[derive(PartialEq, Eq, Clone, Copy)]
enum Code {
    Any,
    R,
    O,
    Y,
    G,
    B,
    V,
}

type Barcode = Vec<Code>;

impl TryFrom<char> for Code {
    type Error = anyhow::Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        use Code::*;
        Ok(match value {
            'r' => R,
            'o' => O,
            'y' => Y,
            'g' => G,
            'b' => B,
            'v' => V,
            '?' => Any,
            c => bail!("unexpected characted: {c}"),
        })
    }
}

impl Into<char> for &Code {
    fn into(self) -> char {
        use Code::*;
        match self {
            Any => '?',
            R => 'r',
            O => 'o',
            Y => 'y',
            G => 'g',
            B => 'b',
            V => 'v',
        }
    }
}

impl Debug for Code {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", Into::<char>::into(self))
    }
}

fn parse(input: &str) -> Result<Vec<Barcode>> {
    input
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| c.try_into())
                .collect::<Result<Vec<_>>>()
        })
        .collect()
}

fn check(pattern: &mut [Code], start: usize, barcode: &[Code]) -> bool {
    use Code::*;
    let n = pattern.len();
    for (i, &c) in barcode[start..].iter().enumerate() {
        let index = i % n;
        let check = pattern[index];
        if check == Any {
            pattern[index] = c;
        } else if c != Any && c != check {
            return false;
        }
    }
    true
}

fn solve(barcode: &[Code]) -> usize {
    use Code::*;
    let mut pattern = Vec::with_capacity(barcode.len());
    let Some(start) = barcode
        .iter()
        .enumerate()
        .find_map(|(i, c)| (!matches!(c, Any)).then_some(i))
    else {
        return 1;
    };
    loop {
        pattern.push(Any);
        if check(&mut pattern, start, barcode) {
            return pattern.len();
        }
        pattern.fill(Any);
    }
}

fn part1(input: &[Barcode]) -> usize {
    input.into_iter().map(|barcode| solve(barcode)).sum()
}

fn part2(input: Vec<Barcode>) -> usize {
    let barcode = input.into_iter().flatten().collect::<Vec<_>>();
    solve(&barcode)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE1: &str = include_str!("../example1.txt");
    const EXAMPLE2: &str = include_str!("../example2.txt");

    #[test]
    fn test_part1() {
        let parsed = parse(EXAMPLE1).unwrap();
        assert_eq!(part1(&parsed), 16);
    }

    #[test]
    fn test_part2() {
        let parsed = parse(EXAMPLE2).unwrap();
        assert_eq!(part2(parsed), 16);
    }
}
