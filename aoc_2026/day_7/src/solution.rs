use std::collections::{HashMap, VecDeque};

use crate::error::Result;
pub struct Solution;

type Point = (i32, i32);

#[derive(Debug, Clone)]
enum Line<'a> {
    Is(&'a str, Point),
    From(&'a str, Point, &'a str),
    Between(&'a str, (&'a str, &'a str)),
}

impl Solution {
    pub fn part_1(input: &str) -> Result<String> {
        let solved_coords = solve(input);
        let shovel_coords = solved_coords.get("SHOVEL").unwrap_or(&(0, 0));
        let result = format!("{},{}", &shovel_coords.0, &shovel_coords.1);

        Ok(result)
    }

    pub fn part_2(input: &str) -> Result<String> {
        let solved_coords = solve(input);

        // let nodes = vec![

        // ].iter().flat_map(|node| solved_coords.get(node)|);
        // println!("{:#?}", solved_coords);
        let shovel_coords = solved_coords.get(&"GVT").unwrap_or(&(0, 0));
        let result = format!("{},{}", &shovel_coords.0, &shovel_coords.1);

        Ok(result)
    }
}

fn solve<'a>(input: &'a str) -> HashMap<&'a str, (i32, i32)> {
    let lines = parse(input);

    let lines = lines.into_iter().fold(HashMap::new(), |mut acc, line| {
        match line {
            Line::Is(node, _) => {
                let entry = acc.entry(node).or_insert(vec![]);
                entry.push(line);
            }
            Line::Between(node, _) => {
                let entry = acc.entry(node).or_insert(vec![]);
                entry.push(line);
            }
            Line::From(node, _, _) => {
                // that's a direct line, but we can make an inverse one as well
                let entry = acc.entry(node).or_insert(vec![]);
                entry.push(line);
            }
        };

        acc
    });

    let expanded_lines = lines
        .values()
        .flatten()
        .map(|x| x.clone())
        .collect::<Vec<Line<'a>>>();
    let dir_graph = directed_graph(&expanded_lines);

    let order = kahn_sorting(&dir_graph);

    println!("{order:?}");

    let mut solved_coords = HashMap::new();
    for node in order {
        if let Some(lines) = lines.get(&node) {
            if node == "X" {
                println!("{lines:?}");
            }

            for line in lines {
                match line {
                    Line::Is(_, point) => {
                        solved_coords.entry(node).or_insert(*point);
                    }
                    Line::From(_, (dx, dy), from) => {
                        // add this level from should be solved already
                        if let Some(point) = solved_coords.get(from) {
                            let new_point = (point.0 + dx, point.1 + dy);
                            solved_coords.entry(node).or_insert(new_point);
                        }
                    }
                    Line::Between(_, (p1, p2)) => {
                        match (solved_coords.get(p1), solved_coords.get(p2)) {
                            (Some(p1), Some(p2)) => {
                                let new_point = between(*p1, *p2);
                                solved_coords.entry(node).or_insert(new_point);
                            }
                            _ => {}
                        }
                    }
                };
            }
        }
    }

    solved_coords
}

fn between(p1: Point, p2: Point) -> Point {
    ((p1.0 + p2.0) / 2, (p1.1 + p2.1) / 2)
}

fn directed_graph<'a>(lines: &Vec<Line<'a>>) -> HashMap<&'a str, Vec<&'a str>> {
    lines
        .iter()
        .filter(|line| matches!(line, Line::From(_, _, _) | Line::Between(_, (_, _))))
        .fold(HashMap::new(), |mut acc, line| {
            let (node, deps) = match line {
                Line::From(node, _, from) => (node, vec![from]),
                Line::Between(node, (from, to)) => (node, vec![from, to]),
                _ => panic!("should not get here filtered above!"),
            };

            for from in deps {
                let entry = acc.entry(from).or_insert(vec![]);
                entry.push(node);
            }

            acc
        })
}

// Kahn's algorithm or topological sortiing
fn kahn_sorting<'a>(graph: &HashMap<&'a str, Vec<&'a str>>) -> Vec<&'a str> {
    // the first step in kahn's algorithm is to calculate the in_degree
    // which is a fancy way to say the count of how many nodes is dependent on the existing
    let mut in_degree: HashMap<&'a str, usize> = HashMap::new();

    for (prereq, dependents) in graph {
        in_degree.entry(prereq).or_insert(0);

        for dep in dependents {
            *in_degree.entry(dep).or_insert(0) += 1;
        }
    }

    let mut queue = in_degree
        .iter()
        .filter_map(|(node, val)| if *val == 0 { Some(*node) } else { None })
        .collect::<VecDeque<&'a str>>();

    let mut order = vec![];

    while let Some(node) = queue.pop_front() {
        order.push(node);

        if let Some(dependents) = graph.get(node) {
            for dep in dependents {
                if let Some(degree) = in_degree.get_mut(dep) {
                    *degree -= 1;

                    if *degree == 0 {
                        queue.push_back(dep);
                    }
                }
            }
        }
    }

    order
}

fn parse<'a>(input: &'a str) -> Vec<Line<'a>> {
    input
        .lines()
        .map(|line| match line.trim() {
            line if line.contains(" is at ") => {
                let (node, coords) = line.split_once(" is at ").unwrap_or_default();
                let (from, to) = coords.split_once(",").unwrap_or_default();
                let from = from.parse::<i32>().unwrap_or_default();
                let to = to.parse::<i32>().unwrap_or_default();

                Line::Is(node, (from, to))
            }
            line if line.contains("is between") => {
                let (node, from_parts) = line.split_once(" is between ").unwrap_or_default();
                let between = from_parts.split_once(" and ").unwrap_or_default();

                Line::Between(node, between)
            }
            // is at case
            line => {
                let (node, is_parts) = line.split_once(" is ").unwrap_or_default();
                let (coords, from) = is_parts.split_once(" from ").unwrap_or_default();

                let coords: Vec<i32> = coords.split(",").flat_map(|x| x.parse::<i32>()).collect();
                Line::From(node, (coords[0], coords[1]), from)
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_part_1() -> Result<()> {
        let input = r#"A is at 10606,13707
        B is +17,-161 from A
        C is -91,+60 from D
        E is at 10379,13888
        G is +0,-0 from H
        SHOVEL is between F and C
        F is at 9960,13817
        D is between E and B"#;
        assert_eq!(Solution::part_1(input)?, "10185,13797");

        Ok(())
    }

    #[test]
    fn test_part_2() -> Result<()> {
        let input = r#""#;
        assert_eq!(Solution::part_2(input)?, "");

        Ok(())
    }
}
