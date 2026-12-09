use std::collections::{HashMap, HashSet, VecDeque};

use anyhow::{Result, anyhow};
use common::time;
use glam::{IVec2, Mat2, Vec2};

type Graph = HashMap<i32, Vec<i32>>;

const INPUT: &str = include_str!("../input.txt");

fn main() -> Result<()> {
    let graph = time!(parse(INPUT)?);
    println!("{}", time!(part1(&graph)));
    println!(
        "{}",
        time!(part2(
            &graph,
            [IVec2::new(47, 30), IVec2::new(29, 59), IVec2::new(56, 35)],
            2026
        ))
    );
    Ok(())
}

fn parse(input: &str) -> Result<Graph> {
    fn parse_line(l: &str) -> Result<(i32, Vec<i32>)> {
        let (left, right) = l.split_once('-').ok_or(anyhow!("missing required '-'"))?;
        let id = left.parse()?;
        let ids = right
            .split(',')
            .map(|id| id.parse::<i32>().map_err(|e| anyhow!(e)))
            .collect::<Result<Vec<_>>>()?;
        Ok((id, ids))
    }
    let mut graph = Graph::new();
    for line in input.lines().map(parse_line) {
        let (from, connection) = line?;
        for to in connection {
            graph.entry(from).or_default().push(to);
            graph.entry(to).or_default().push(from);
        }
    }
    Ok(graph)
}

fn grid(graph: &Graph) -> HashMap<i32, (i32, i32)> {
    let mut visited = HashMap::new();
    let Some(start) = graph.iter().find_map(|(v, e)| (e.len() == 2).then_some(*v)) else {
        unreachable!("fix your input");
    };
    visited.insert(start, (0, 0));
    let first = graph[&start][0];
    let second = graph[&start][1];
    visited.insert(first, (0, 1));
    visited.insert(second, (1, 0));
    let mut queue = graph[&first]
        .iter()
        .chain(graph[&second].iter())
        .cloned()
        .collect::<VecDeque<_>>();
    while let Some(neigh) = queue.pop_front() {
        let (known, new): (Vec<_>, Vec<_>) = graph[&neigh]
            .iter()
            .cloned()
            .partition(|v| visited.contains_key(v));
        if known.len() == 1 {
            // we're on the top/left edge of the square grid.
            match visited[&known[0]] {
                (0, y) => visited.insert(neigh, (0, y + 1)),
                (x, 0) => visited.insert(neigh, (x + 1, 0)),
                _ => unreachable!(""),
            };
        } else {
            // top and left neighbors are kown
            let (x1, y1) = visited[&known[0]];
            let (x2, y2) = visited[&known[1]];
            // x1 == x2 or y1 == y2
            visited.insert(neigh, (x1.max(x2), y1.max(y2)));
        }
        for n in new {
            if !queue.contains(&n) {
                queue.push_back(n);
            }
        }
    }
    visited
}

fn part1(graph: &Graph) -> i32 {
    let side_len = (graph.len() as f32).sqrt() as i32;
    grid(graph)
        .iter()
        .find_map(|(&v, &(x, y))| (x == y && x == side_len / 2).then_some(v))
        .unwrap()
}

fn part2(graph: &Graph, ids: [IVec2; 3], target: i32) -> IVec2 {
    let grid = grid(graph);

    let p = IVec2::from(grid[&target]).as_vec2();

    let p1 = IVec2::from(grid[&1]).as_vec2();
    let p2 = IVec2::from(grid[&2]).as_vec2();
    let p3 = IVec2::from(grid[&3]).as_vec2();

    let q1 = ids[0].as_vec2();
    let q2 = ids[1].as_vec2();
    let q3 = ids[2].as_vec2();

    // we cancel the translation by sending p1 to 0 and q1 to 0 in their
    // respective coordinate system.
    let e2 = p2 - p1;
    let e3 = p3 - p1;

    let f2 = q2 - q1;
    let f3 = q3 - q1;

    // Solve for the matrix equation A * E = F
    // where :
    //    A is the unknown ( a b c d )
    //    E = [ e2 e3 ], F = [ f2 f3 ]
    // A = F * E^{-1}
    // E^{-1} = 1 / det(E) * [ e3y -e3x ]
    //                       [ -e2y e2x ]
    let E = Mat2::from_cols(e2, e3);
    let F = Mat2::from_cols(f2, f3);

    let A = F * E.try_inverse().expect("E should not be degenerate");

    // we find the translation by sending p1 to q1 in q1's coordinates.
    let t = q1 - A * p1;

    let q = A * p + t;

    q.as_ivec2()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../example.txt");

    #[test]
    fn test_part1() {
        let parsed = parse(EXAMPLE).unwrap();
        assert_eq!(part1(&parsed), 6);
    }

    #[test]
    fn test_part2() {
        let parsed = parse(EXAMPLE).unwrap();
        assert_eq!(
            part2(
                &parsed,
                [IVec2::new(11, 20), IVec2::new(10, 22), IVec2::new(12, 20)],
                7
            ),
            IVec2::new(12, 22),
        );
    }
}
