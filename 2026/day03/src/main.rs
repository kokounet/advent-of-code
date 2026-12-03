use std::collections::BTreeSet;

use anyhow::Result;
use common::time;

const INPUT: &str = include_str!("../input.txt");

fn main() -> Result<()> {
    let parsed = time!(parse(INPUT)?);
    println!("{}", time!(part1(&parsed)));
    println!("{}", time!(part2(&parsed)));
    Ok(())
}

type Map = BTreeSet<(i32, i32)>;

fn parse(input: &str) -> Result<Map> {
    Ok(input
        .lines()
        .enumerate()
        .flat_map(|(row, line)| {
            line.chars()
                .enumerate()
                .filter_map(move |(col, c)| (c == '#').then_some((row as i32, col as i32)))
        })
        .collect())
}

fn part1(map: &Map) -> i32 {
    let mut squares = BTreeSet::new();
    let mut map = map.clone();
    while let Some(topleft) = map.pop_first() {
        let (oy, ox) = topleft;
        for &topright in &map {
            let (y, x) = topright;
            if y != oy {
                // no more axis-aligned square candidates exist for this point
                break;
            }
            // Guaranty: x > ox
            let side = x.abs_diff(ox) as i32;
            let botleft = (oy + side, ox);
            let botright = (oy + side, ox + side);
            if map.contains(&botleft) && map.contains(&botright) {
                squares.insert((topleft, topright, botleft, botright));
            }
        }
    }
    squares.len() as i32
}

fn part2(map: &Map) -> i32 {
    let mut squares = BTreeSet::new();
    let mut map = map.clone();
    while let Some(topleft) = map.pop_first() {
        let (oy, ox) = topleft;
        for &topright in &map {
            let (y, x) = topright;
            if y < oy {
                // no more axis-aligned square candidates exist for this point
                continue;
            } // Guaranty: y > oy
            if x <= ox {
                // only look in the bottom-right quadrent for another vertex of the square
                continue;
            } // Guaranty: x > ox
            let (dx, dy) = (x.abs_diff(ox) as i32, y.abs_diff(oy) as i32);
            let botleft = (oy + dx, ox - dy);
            let botright = (oy + dx + dy, ox + dx - dy);
            if map.contains(&botleft) && map.contains(&botright) {
                squares.insert((topleft, topright, botleft, botright));
            }
        }
    }
    squares.len() as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLES1: [&'static str; 10] = [
        "\
#...#
.....
.....
.....
#...#",
        "\
.#..#
.....
.....
.#..#
.....",
        "\
.....
.....
.##..
.##..
.....",
        "\
#.###
.##.#
##.##
.#.#.
.##.#",
        "\
#..#
.##.
.##.
#..#",
        "\
#...#
.....
..#.#
.....
#.#.#",
        "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
        "\
.##..
.##.#
.....
#.##.
..##.",
        "\
#.#.#
.....
#.#.#
.....
#.#.#",
        "\
#####
#####
#####
#####
#####",
    ];

    const RESULTS1: [i32; 10] = [1, 1, 1, 1, 2, 2, 2, 2, 5, 30];

    const EXAMPLES2: [&'static str; 8] = [
        "\
#...#
.....
.....
.....
#...#",
        "\
.#...
....#
.....
#....
...#.",
        "\
..#..
.....
#...#
.....
..#..",
        "\
....#..
.......
#......
.......
......#
.......
..#....
",
        "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
        "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
        "\
#.###
.##.#
##.##
.#.#.
.##.#",
        "\
#######
#######
#######
#######
#######
#######
#######
",
    ];

    const RESULTS2: [i32; 8] = [1, 1, 1, 1, 6, 6, 5, 196];

    #[test]
    fn test_part1() {
        for (i, (example, result)) in EXAMPLES1.iter().zip(RESULTS1).enumerate() {
            let parsed = parse(example).unwrap();
            assert_eq!(part1(&parsed), result, "example {}:\n{}", i, example);
        }
    }

    #[test]
    fn test_part2() {
        for (i, (example, result)) in EXAMPLES2.iter().zip(RESULTS2).enumerate() {
            let parsed = parse(example).unwrap();
            assert_eq!(part2(&parsed), result, "example {}:\n{}", i, example);
        }
    }
}
