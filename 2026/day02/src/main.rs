use anyhow::{Error, Result, anyhow};
use common::time;
use itertools::Itertools;

const INPUT: &str = include_str!("../input.txt");

fn main() -> Result<()> {
    let program = time!(parse(INPUT)?);
    println!("{}", time!(part1(&program)));
    println!("{}", time!(part2(&program)));
    Ok(())
}

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
enum Waypoint {
    R = 0,
    O = 1,
    Y = 2,
    G = 3,
    B = 4,
    V = 5,
}

impl TryFrom<char> for Waypoint {
    type Error = Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        use Waypoint::*;
        match value {
            'r' => Ok(R),
            'o' => Ok(O),
            'y' => Ok(Y),
            'g' => Ok(G),
            'b' => Ok(B),
            'v' => Ok(V),
            c => Err(anyhow!("unexpected character: `{}`", c)),
        }
    }
}

fn parse(input: &str) -> Result<Vec<Waypoint>> {
    input
        .chars()
        .filter_map(|c| (!c.is_whitespace()).then(|| c.try_into()))
        .collect::<Result<Vec<_>, _>>()
}

fn distance(from: &Waypoint, to: &Waypoint) -> i32 {
    let from = *from as i32;
    let to = *to as i32;
    (to - from - 1).rem_euclid(6) + 1
}

fn part1(input: &[Waypoint]) -> i32 {
    use Waypoint::*;
    input
        .iter()
        .fold((&R, 0), |(from, acc), to| (to, acc + distance(from, to)))
        .1
}

fn part2(input: &[Waypoint]) -> i32 {
    use Waypoint::*;
    let counts = input.iter().cloned().counts();
    let mut counts = counts.into_iter().collect::<Vec<_>>();
    counts.sort_unstable_by_key(|&(w, _)| -(w as i32 - 1).rem_euclid(6));
    counts
        .into_iter()
        .fold((R, 0), |(from, mut acc), (to, count)| {
            let count = count as i32; // count is guaranteed to be >= 1
            acc += distance(&from, &to) + (count - 1) * distance(&to, &to);
            (to, acc)
        })
        .1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_distance() {
        use Waypoint::*;
        assert_eq!(distance(&R, &R), 6);
        assert_eq!(distance(&R, &O), 1);
        assert_eq!(distance(&R, &Y), 2);
        assert_eq!(distance(&R, &G), 3);
        assert_eq!(distance(&R, &B), 4);
        assert_eq!(distance(&R, &V), 5);

        assert_eq!(distance(&B, &R), 2);
        assert_eq!(distance(&B, &O), 3);
        assert_eq!(distance(&B, &Y), 4);
        assert_eq!(distance(&B, &G), 5);
        assert_eq!(distance(&B, &B), 6);
        assert_eq!(distance(&B, &V), 1);
    }

    #[test]
    fn test_part1() {
        let parsed = parse("roygbv\n").unwrap();
        assert_eq!(part1(&parsed), 11);
        let parsed = parse("vbgyor\n").unwrap();
        assert_eq!(part1(&parsed), 30);
        let parsed = parse("vvvvvv\n").unwrap();
        assert_eq!(part1(&parsed), 35);
    }

    #[test]
    fn test_part2() {
        let parsed = parse("vrvbvg").unwrap();
        assert_eq!(part2(&parsed), 33);
        let parsed = parse("groovyyoyo").unwrap();
        assert_eq!(part2(&parsed), 55);
        let parsed = parse("roygbvroygbvroygbv").unwrap();
        assert_eq!(part2(&parsed), 103);
    }
}
