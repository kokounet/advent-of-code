use std::collections::{HashMap, VecDeque};

use anyhow::Result;
use common::time;
use glam::IVec2;
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::tag,
    character::complete::{alpha1, char, i32, line_ending},
    multi::separated_list0,
};
use petgraph::Graph;
use smol_str::SmolStr;

const INPUT: &str = include_str!("../input.txt");

fn main() -> Result<()> {
    let (_, instructions) = time!(parse(INPUT)?);
    println!("{}", time!(part1(&instructions, "SHOVEL".into())));
    println!("{}", time!(part2(&instructions, "X".into())));
    Ok(())
}

#[derive(Debug, Clone)]
enum Instruction {
    At(IVec2),
    Relative(SmolStr, IVec2),
    Between(SmolStr, SmolStr),
}

fn part1(instructions: &[(SmolStr, Instruction)], target: SmolStr) -> IVec2 {
    let _ = instructions;
    let mut locations = instructions
        .iter()
        .map(|(k, i)| {
            if let &Instruction::At(pos) = i {
                (k.clone(), Some(pos))
            } else {
                (k.clone(), None)
            }
        })
        .collect::<HashMap<_, _>>();

    let instructions = instructions.iter().cloned().collect();

    resolve_dfs(&mut locations, &instructions, &target)
}

fn resolve_dfs(
    locations: &mut HashMap<SmolStr, Option<IVec2>>,
    instructions: &HashMap<SmolStr, Instruction>,
    target: &SmolStr,
) -> IVec2 {
    if let &Some(loc) = locations
        .get(target)
        .expect(&format!("{} not found", target))
    {
        return loc;
    }

    let loc = match &instructions[target] {
        Instruction::Relative(to, offset) => resolve_dfs(locations, instructions, to) + offset,
        Instruction::Between(a, b) => {
            (resolve_dfs(locations, instructions, a) + resolve_dfs(locations, instructions, b)) / 2
        }
        Instruction::At(_) => unreachable!(),
    };
    locations.insert(target.clone(), Some(loc));
    loc
}

fn part2(instructions: &[(SmolStr, Instruction)], target: SmolStr) -> IVec2 {
    let infered = instructions.iter().filter_map(|(k, i)| {
        if let Instruction::Relative(from, offset) = i {
            Some((from.clone(), Instruction::Relative(k.clone(), -*offset)))
        } else {
            None
        }
    });

    let mut ids = HashMap::new();
    // Node weight is the position, edge weight are the offset.
    let mut deps = Graph::new();
    for (node, instruction) in instructions.into_iter().cloned() {
        let id = *ids
            .entry(node.clone())
            .or_insert_with(|| deps.add_node(None));
        match instruction {
            Instruction::At(pos) => deps[id] = Some(pos),
            Instruction::Relative(from, offset) => {
                let id_from = *ids
                    .entry(from.clone())
                    .or_insert_with(|| deps.add_node(None));
                deps.add_edge(id, id_from, Some(offset));
                deps.add_edge(id_from, id, Some(-offset));
            }
            Instruction::Between(a, b) => {
                let id_a = *ids.entry(a.clone()).or_insert_with(|| deps.add_node(None));
                let id_b = *ids.entry(b.clone()).or_insert_with(|| deps.add_node(None));
                deps.add_edge(id, id_a, None);
                deps.add_edge(id, id_b, None);
            }
        }
    }

    IVec2::ZERO
}

fn parse(input: &str) -> IResult<&str, Vec<(SmolStr, Instruction)>> {
    separated_list0(line_ending, parse_line).parse(input)
}

fn parse_line(input: &str) -> IResult<&str, (SmolStr, Instruction)> {
    alt((parse_at, parse_relative, parse_between)).parse(input)
}

fn parse_at(input: &str) -> IResult<&str, (SmolStr, Instruction)> {
    let (rest, (name, _, x, _, y)) = (alpha1, tag(" is at "), i32, char(','), i32).parse(input)?;
    Ok((rest, (name.into(), Instruction::At(IVec2::new(x, y)))))
}

fn parse_relative(input: &str) -> IResult<&str, (SmolStr, Instruction)> {
    let (rest, (name, _, x, _, y, _, from)) = (
        alpha1,
        tag(" is "),
        i32,
        char(','),
        i32,
        tag(" from "),
        alpha1,
    )
        .parse(input)?;
    Ok((
        rest,
        (
            name.into(),
            Instruction::Relative(from.into(), IVec2::new(x, y)),
        ),
    ))
}

fn parse_between(input: &str) -> IResult<&str, (SmolStr, Instruction)> {
    let (rest, (name, _, a, _, b)) =
        (alpha1, tag(" is between "), alpha1, tag(" and "), alpha1).parse(input)?;
    Ok((
        rest,
        (name.into(), Instruction::Between(a.into(), b.into())),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../example.txt");

    #[test]
    fn test_part1() {
        let (_, instructions) = parse(EXAMPLE).unwrap();
        assert_eq!(
            part1(&instructions, "SHOVEL".into()),
            IVec2::new(10185, 13797)
        );
    }
}
