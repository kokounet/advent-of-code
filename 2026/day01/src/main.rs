use std::collections::HashMap;

use anyhow::{Result, anyhow};
use common::time;

const INPUT: &str = include_str!("../input.txt");

fn main() -> Result<()> {
    let parsed = time!(parse(INPUT)?);
    println!("{}", time!(part1(parsed.clone())));
    println!("{}", time!(part2(parsed)));
    Ok(())
}

fn parse(input: &str) -> Result<HashMap<i32, i32>> {
    input.lines().fold(Ok(HashMap::new()), |acc, line| {
        let id = line.parse::<i32>()?;
        let Ok(mut acc) = acc else {
            return Err(anyhow!(""));
        };
        acc.entry(id).and_modify(|e| *e += 1).or_insert(1);
        Ok(acc)
    })
}

fn part1(counts: HashMap<i32, i32>) -> i32 {
    let mut counts = counts.into_iter().collect::<Vec<_>>();
    counts.sort_unstable_by_key(|(_, count)| -*count);
    counts[0].0 * counts[1].0 * counts[2].0
}

fn part2(counts: HashMap<i32, i32>) -> i32 {
    let mut counts = counts.into_iter().collect::<Vec<_>>();
    counts.sort_unstable_by_key(|(_, count)| *count);
    counts[0].0 * counts[1].0 * counts[2].0
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../example.txt");

    #[test]
    fn test_part1() {
        let parsed = parse(EXAMPLE).unwrap();
        assert_eq!(part1(parsed), 186276);
    }

    #[test]
    fn test_part2() {
        let parsed = parse(EXAMPLE).unwrap();
        assert_eq!(part2(parsed), 193050);
    }
}
