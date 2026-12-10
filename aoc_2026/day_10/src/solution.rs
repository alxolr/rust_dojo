use std::{cmp::Ordering, collections::BinaryHeap, fmt::Debug};

use crate::error::Result;
pub struct Solution;

// Thoughts:
// Due to the mental damage received in prev days I spent more time checking the input
// and found some observations
// we got multiple grids, inside the grids there are multiple smaller grids as well, the good news is
// that there are no intersecting paths for the trains so pretty much each train is bounded in it's own
// smaller grid, and it's separated by a wall of "#"
//
// Given this fact a way to solve this problem will be to run djikstra from all train starts and get
// the shortest path to the destination, and then we sum for inside grids and multiple from the big ones
//
// Part 2 I don't even have ideas how to tackle

type Grid = Vec<Vec<char>>;
type Point = (isize, isize);

#[derive(Debug, Eq, PartialEq)]
struct Node {
    cost: usize,
    point: Point,
}

impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

// we compare the cost for a min-heap we need other to be first
// for max heap self will be first
impl Ord for Node {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other
            .cost
            .cmp(&self.cost)
            .then_with(|| self.point.cmp(&other.point))
    }
}

impl Solution {
    pub fn part_1(input: &str) -> Result<u64> {
        let grids = parse(input);

        let result = grids.iter().map(solve_grid).fold(1, |mut acc, it| {
            acc *= it;
            acc
        });

        Ok(result)
    }

    pub fn part_2(_input: &str) -> Result<i32> {
        Ok(0)
    }
}

fn inputs(grid: &Vec<Vec<char>>, input: char) -> Vec<Point> {
    let mut starts = vec![];

    for (row, line) in grid.iter().enumerate() {
        for (col, term) in line.iter().enumerate() {
            if term == &input {
                starts.push((row as isize, col as isize));
            }
        }
    }

    starts
}

fn solve_grid(grid: &Vec<Vec<char>>) -> u64 {
    let rows = grid.len();
    let cols = grid[0].len();
    let mut distances = vec![vec![999; cols]; rows];

    let starts = inputs(grid, '@');
    let ends = inputs(grid, 'S');

    let mut heap = starts
        .into_iter()
        .map(|point| Node { cost: 0, point })
        .collect::<BinaryHeap<Node>>();

    // cardinal directions deltas (up, down, left, right)
    let deltas = [(-1isize, 0isize), (1, 0), (0, -1), (0, 1)];

    while let Some(node) = heap.pop() {
        // we get the prev distance and compare with current one
        let (row, col) = coords(&node.point);
        // we go for shortest path
        distances[row][col] = distances[row][col].min(node.cost);

        let directions = deltas.iter().filter_map(|(dx, dy)| {
            let row = node.point.0 + dx;
            let col = node.point.1 + dy;

            match get_safe(grid, row, col) {
                Some(ch) => {
                    if ch == '.' || ch == 'S' {
                        // check if thew new cost is less than the prev one
                        let existing_distance = distances[row as usize][col as usize];
                        let new_distance = node.cost + 1;

                        if new_distance < existing_distance {
                            Some(Node {
                                cost: node.cost + 1,
                                point: (row, col),
                            })
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                }
                None => None,
            }
        });

        heap.extend(directions);
    }

    ends.iter()
        .map(coords)
        .map(|(row, col)| (distances[row][col]) as u64)
        .sum::<u64>()
}

fn get_safe(grid: &Vec<Vec<char>>, row: isize, col: isize) -> Option<char> {
    let rows = grid.len() as isize;
    let cols = grid[0].len() as isize;

    if row >= 0 && row < rows && col >= 0 && col < cols {
        Some(grid[row as usize][col as usize])
    } else {
        None
    }
}

fn coords(point: &Point) -> (usize, usize) {
    (point.0 as usize, point.1 as usize)
}

fn parse(input: &str) -> Vec<Grid> {
    input
        .split("\n\n")
        .map(|small| {
            small
                .lines()
                .map(|line| line.trim().chars().collect())
                .collect()
        })
        .collect()
}

// fn print_grid<T: Debug>(grid: &Vec<Vec<T>>) {
//     for row in grid {
//         for col in row {
//             print!("{:^4?}", col);
//         }
//         println!("");
//     }
// }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_part_1() -> Result<()> {
        let input = r#"###################
        #@#...#@....#@....#
        #.#.#.#.###.#.#####
        #...#.#.#.#.#.#...#
        #.#####.#.#.#.#.#.#
        #....S#...#S#...#S#
        ###################

        #########################
        #@..#.#@....#@..#.#@....#
        #.###.#.#####.#.#.#####.#
        #.....#.#...#.#.#.#.#...#
        #####.#.#.###.###.#.#.###
        #....S#....S#....S#....S#
        #########################

        #########################
        #@..#...#@....#.#@......#
        #.#.#.#.#.#####.#.#.#####
        #.#...#.#.#.....#.#.....#
        #.#######.#.###.#.#####.#
        #...#...#.#...#.#.#...#.#
        #.#.#.###.###.#.#.###.#.#
        #.#....S#.....#S#...#..S#
        #########################"#;
        assert_eq!(Solution::part_1(input)?, 48384);

        Ok(())
    }

    #[test]
    fn test_part_2() -> Result<()> {
        let input = r#""#;
        assert_eq!(Solution::part_2(input)?, 0);

        Ok(())
    }
}
