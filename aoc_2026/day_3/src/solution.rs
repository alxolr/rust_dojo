use crate::error::Result;
pub struct Solution;

type Point = (isize, isize);

impl Solution {
    pub fn part_1(input: &str) -> Result<i32> {
        let grid = parse(input);
        let size = grid.len();

        let mut counts = 0;

        // we check all starting points if they are # that will be the top left corner
        // then we will expand the square on the right from distance 0 to distance size
        // and check the other three points top right, bottom right, bottom left, if all are # than
        // that's a square
        for row in 0..size - 1 {
            for col in 0..size - 1 {
                let point = (row as isize, col as isize);
                if is_tree(&grid, point) {
                    for distance in 1..(size - row) {
                        if is_square(&grid, point, distance as isize) {
                            counts += 1;
                        }
                    }
                }
            }
        }

        Ok(counts)
    }

    pub fn part_2(input: &str) -> Result<i32> {
        let grid = parse(input);
        let size = grid.len();

        // the idea is that we find the first tree and the moment we found one we search on the right
        // any other tree, once we found another tree we have a line and we can calculate the other two
        // points to form the square, we get the points and if there are trees that's a square
        // why only on the right ? to limit the amount of computations the idea is that we will find always
        // the top right side of the square and out of it we can compute the rest of the square

        let mut counts = 0;
        for row in 0..size - 1 {
            for col in 0..size - 1 {
                let point = (row as isize, col as isize);

                if is_tree(&grid, point) {
                    // now we need to search all other trees strictly inclusive on the right
                    for right_row in row..size {
                        for right_col in col + 1..size {
                            let right_point = (right_row as isize, right_col as isize);
                            if is_tree(&grid, right_point) {
                                if is_square_from_line(&grid, point, right_point) {
                                    counts += 1;
                                }
                            }
                        }
                    }
                }
            }
        }

        Ok(counts)
    }
}

fn is_square_from_line(grid: &Vec<Vec<char>>, p1: Point, p2: Point) -> bool {
    let (tr_row, tr_col) = p1;
    let (br_row, br_col) = p2;

    let delta_row = br_row - tr_row;
    let delta_col = br_col - tr_col;

    let top_left = (tr_row + delta_col, tr_col - delta_row);
    let bottom_left = (br_row + delta_col, br_col - delta_row);

    [
        is_tree(grid, top_left),    // top right
        is_tree(grid, bottom_left), // bottom left
    ]
    .iter()
    .all(|flag| *flag)
}

fn is_tree(grid: &Vec<Vec<char>>, (row, col): Point) -> bool {
    match get_value(grid, row, col) {
        Some(ch) if ch == '#' => true,
        _ => false,
    }
}

fn is_square(grid: &Vec<Vec<char>>, (row, col): Point, distance: isize) -> bool {
    [
        is_tree(grid, (row, col + distance)),            // top right
        is_tree(grid, (row + distance, col)),            // bottom left
        is_tree(grid, (row + distance, col + distance)), // bottom right
    ]
    .iter()
    .all(|flag| *flag)
}

fn get_value(grid: &Vec<Vec<char>>, i: isize, j: isize) -> Option<char> {
    let size = grid.len() as isize;

    if i >= 0 && i < size && j >= 0 && j < size {
        Some(grid[i as usize][j as usize])
    } else {
        None
    }
}

fn parse(input: &str) -> Vec<Vec<char>> {
    input
        .trim()
        .lines()
        .map(|line| line.trim().chars().collect::<Vec<char>>())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() -> Result<()> {
        let input = r#"#.#.#
        .....
        #.#.#
        .....
        #.#.#"#;
        assert_eq!(Solution::part_1(input)?, 5);

        Ok(())
    }

    #[test]
    fn test_part_2() -> Result<()> {
        let input = r#"#..#..#
        .......
        .......
        #..#..#
        .......
        .......
        #..#..#"#;
        assert_eq!(Solution::part_2(input)?, 6);

        Ok(())
    }
}
