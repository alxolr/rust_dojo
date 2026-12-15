use std::collections::{HashMap, HashSet, VecDeque};

use nom::{
    bytes::tag,
    character::complete::{
        char, line_ending, multispace0, not_line_ending, space0, u16 as parse_u16,
    },
    multi::{separated_list0, separated_list1},
    sequence::{delimited, separated_pair, terminated},
    IResult, Parser,
};

use crate::error::Result;
pub struct Solution;

// standard bfs algorithm
fn shortest_path(
    from: u16,
    to: u16,
    graph: &HashMap<u16, Vec<u16>>,
    memo: &mut HashMap<(u16, u16), u16>,
    visited: &mut HashSet<u16>,
) -> u16 {
    if let Some(&result) = memo.get(&(from, to)) {
        return result;
    }

    visited.clear();
    visited.insert(from);

    let mut queue = VecDeque::from([(0u16, from)]);

    while let Some((distance, node)) = queue.pop_front() {
        if node == to {
            memo.insert((from, to), distance);
            return distance;
        }

        if let Some(children) = graph.get(&node) {
            for &child in children {
                if visited.insert(child) {
                    queue.push_back((distance + 1, child));
                }
            }
        }
    }

    memo.insert((from, to), u16::MAX);
    u16::MAX
}

impl Solution {
    pub fn part_1(input: &str) -> Result<u16> {
        let graph = parse(input);
        // let's do a simple thingy to see who has the most children

        let mut nodes = graph
            .iter()
            .map(|(node, children)| (*node, children.len()))
            .collect::<Vec<(u16, usize)>>();

        nodes.sort_by(|x, y| x.1.cmp(&y.1));

        // for (node, size) in nodes.iter().rev() {
        //     println!("{node} -> {size}")
        // }

        // that's a fancy term to find the bigest shortest path for a specific node
        // usually you calculate the shortest path with current node with all the other nodes
        // the biggest among them will be the eccentricity of this node for this graph
        let mut eccentricities = HashMap::<u16, u16>::new();
        let mut memoization = HashMap::new(); // we will memoize the already found paths to not waste time

        let mut idx = 0;
        for (from, _) in nodes.iter().rev() {
            let mut distance = 0;
            println!("{} / {}", idx, nodes.len());
            idx += 1;
            for to in graph.keys() {
                if from != to {
                    let path =
                        shortest_path(*from, *to, &graph, &mut memoization, &mut HashSet::new());
                    distance = distance.max(path);
                }
            }

            eccentricities.insert(*from, distance);
        }

        // the smalest value for eccentricity will be the radius of this graph
        // and all the nodes that have eccentricity equal to the radius will be the center of the graph

        let (node, _) = eccentricities
            .into_iter()
            .min_by(|x, y| x.1.cmp(&y.1))
            .unwrap_or((0, 0));

        Ok(node)
    }

    pub fn part_2(_input: &str) -> Result<i32> {
        Ok(0)
    }
}

type Edge = (u16, Vec<u16>);

fn parse_line(input: &str) -> IResult<&str, (u16, Vec<u16>)> {
    delimited(
        space0,
        separated_pair(parse_u16, tag("-"), separated_list0(char(','), parse_u16)),
        space0,
    )
    .parse(input)
}

fn parse_lines(input: &str) -> IResult<&str, Vec<Edge>> {
    terminated(separated_list0(line_ending, parse_line), multispace0).parse(input)
}

fn parse(input: &str) -> HashMap<u16, Vec<u16>> {
    let (_, lines) = parse_lines(input).unwrap_or_default();

    lines
        .into_iter()
        .fold(HashMap::new(), |mut acc, (from, to)| {
            let entry = acc.entry(from).or_insert(vec![]);
            entry.extend(to.clone());

            for item in to {
                let entry = acc.entry(item).or_insert(vec![]);
                entry.push(from);
            }

            acc
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_part_1() -> Result<()> {
        let input = r#"7-8
        6-9,8
        1-4,6
        5-7,6,2
        9-2,4
        3-1
        8-3"#;
        assert_eq!(Solution::part_1(input)?, 6);

        Ok(())
    }

    #[test]
    fn test_part_2() -> Result<()> {
        let input = r#""#;
        assert_eq!(Solution::part_2(input)?, 0);

        Ok(())
    }
}
