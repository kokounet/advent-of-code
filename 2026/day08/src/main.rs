use anyhow::{Result, anyhow};
use common::time;

const INPUT: &str = include_str!("../input.txt");

fn main() -> Result<()> {
    let (seed, start, length) = time!(parse(INPUT)?);
    println!("{}", time!(part1(seed.clone(), start, length)));
    println!("{}", time!(part2(seed, start, length)));
    Ok(())
}

fn parse(input: &str) -> Result<(String, usize, usize)> {
    let mut lines = input.lines();
    let seed = lines
        .next()
        .ok_or(anyhow!("Seed line missing"))?
        .split_once(": ")
        .ok_or(anyhow!("Seed line missing `: `"))?
        .1
        .to_string();
    let start = lines
        .next()
        .ok_or(anyhow!("Start line missing"))?
        .split_once(": ")
        .ok_or(anyhow!("Start line missing `: `"))?
        .1
        .parse::<usize>()?;
    let length = lines
        .next()
        .ok_or(anyhow!("Length line missing"))?
        .split_once(": ")
        .ok_or(anyhow!("Length line missing `: `"))?
        .1
        .parse::<usize>()?;
    Ok((seed, start - 1, length))
}

fn part1(mut seed: String, start: usize, length: usize) -> String {
    let end = start + length;
    seed.reserve(end);
    let mut mask = String::with_capacity(end);
    for n in 1.. {
        let i = n - 1;
        if seed.len() >= end {
            return seed[start..end].to_string();
        }
        mask.clear();
        mask.extend((&seed[i..(i + n)]).chars().rev());
        seed.push_str(&mask);
    }
    unreachable!("escaped an infinite loop")
}

fn part2(seed: String, start: usize, length: usize) -> String {
    let start = 100_000_000_000_000 + start;
    let end = start + length;
    let seed: Vec<_> = seed.chars().collect();
    (start..end).map(|i| solve(&seed, i)).collect()
}

fn solve(seed: &[char], mut i: usize) -> char {
    let n = seed.len();
    if i < n {
        return seed[i];
    }

    #[allow(non_snake_case)]
    fn K(s: usize) -> usize {
        s * (s - 1) / 2
    }

    #[allow(non_snake_case)]
    fn I(s: usize) -> usize {
        2 * (s - 1)
    }

    //                                              i4    j4 i5      j5 i6         j6  i7             j7
    // 0-indices go like: [0 .. n-1  0  2 1  4 3 2  6 5 4 3  8 7 6 5 4  10 9 8 7 6 5   12 11 10 9 8 7 6]
    //              step:            1  2    3      4        5          6              7
    //                 k:            0  1    3      6        10         15             21    23
    //                                                                                       ^
    // so  k(step) = step*(step-1)/2
    //     i(step) = 2*(step-1)
    //     j(step) = step - 1 = i(step) - (step - 1)
    // For example: with n = 5, to solve for i = 28, i.e. k = 23:
    //     - we find the step: 7, we compute its minimum index k(step) = 21
    //     - we find the index it refers to with i(step) = 12 and the offset (k - k(step)) = 2
    // so the new index to solve for is i = 12 - 2 = 10, k = 5:
    //     - we find the step: 3
    //     - we compute k(step) = 3, offset = 2, i(step) = 4
    // so the new index to solve for is i = 4 - 2 = 2
    // we stop by returning seed[2]
    while i >= n {
        let k = (i - n) as f64;
        // compute the number of steps that would make the string long enough
        // to be able to solve for that index (k + 1) == (steps * (steps + 1)) / 2)
        let step = (((1.0 + 8.0 * (k + 1.0)).sqrt() - 1.0) / 2.0).ceil() as usize;
        let k = k as usize;
        // replace the index with its reference
        i = I(step) - (k - K(step));
    }

    seed[i]
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../example.txt");

    #[test]
    fn test_part1() {
        let (seed, start, length) = parse(EXAMPLE).unwrap();
        assert_eq!(part1(seed, start, length), "dceacbed");
    }

    #[test]
    fn test_part2() {
        let (seed, start, length) = parse(EXAMPLE).unwrap();
        assert_eq!(part2(seed, start, length), "edebcaac");
    }
}
