use std::collections::BTreeMap;

use crate::error::Result;
pub struct Solution;

// In general the problem feels like a sudoku puzzle solver
// So a naive algorithm will be find each '.' tile, check its cardinal coordinates
// and try to store all posibilities in a vector
// if there is only one posibility then awesome we can store the result
// we will cycle until there are no changes between current state of the grid and prev state

#[derive(Debug, Clone, Copy)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

type Point = (isize, isize);

fn get_tile(grid: &Vec<Vec<char>>, (row, col): (isize, isize)) -> Option<char> {
    let rows_count = grid.len() as isize;
    let cols_count = grid[0].len() as isize;

    if row >= 0 && row < rows_count && col >= 0 && col < cols_count {
        let tile = grid[row as usize][col as usize];

        Some(tile)
    } else {
        None
    }
}

fn compute_cost(grid: &Vec<Vec<char>>) -> u64 {
    let mut sum = 0;
    for row in 0..grid.len() {
        for col in 0..grid[0].len() {
            let cost = match grid[row][col] {
                '|' => 2,
                '-' => 3,
                '┌' => 5,
                '┐' => 7,
                '└' => 11,
                '┘' => 13,
                _ => 0,
            };

            sum += cost * (1 + row + 1000 * col) as u64
        }
    }

    sum
}

impl Solution {
    pub fn part_1(input: &str) -> Result<u64> {
        let mut grid = parse(input);
        let mut hashmap = BTreeMap::new();

        // print_grid(&grid);

        // initialize the possibilities hashmap
        for row in 0..grid.len() {
            for col in 0..grid[0].len() {
                if grid[row][col] == '.' {
                    // initially we suppose that any value is possibleu
                    hashmap.insert(
                        (row as isize, col as isize),
                        vec!['-', '|', '┐', '┌', '┘', '└'],
                    );
                }
            }
        }

        let mut prev_grid = grid.clone();

        loop {
            for ((row, col), opts) in hashmap.iter_mut() {
                let row = *row as isize;
                let col = *col as isize;

                // let's check if up has open ports to connect from down
                // up needs to be exactly one of |┐┌

                let up = get_tile(&grid, (row - 1, col)).and_then(|val| {
                    if ['|', '┐', '┌', '.'].contains(&val) {
                        Some(val)
                    } else {
                        None
                    }
                });

                match up {
                    None => opts.retain(|it| ['-', '┐', '┌'].contains(it)),
                    Some(ch) => {
                        if ch != '.' {
                            opts.retain(|it| ['|', '┘', '└'].contains(it))
                        }
                    }
                }

                let down = get_tile(&grid, (row + 1, col)).and_then(|val| {
                    if ['|', '┘', '└', '.'].contains(&val) {
                        Some(val)
                    } else {
                        None
                    }
                });

                match down {
                    None => opts.retain(|it| ['-', '┘', '└'].contains(it)),
                    Some(ch) => {
                        if ch != '.' {
                            opts.retain(|it| ['|', '┐', '┌'].contains(it))
                        }
                    }
                }

                let left = get_tile(&grid, (row, col - 1)).and_then(|val| {
                    if ['-', '└', '┌', '.'].contains(&val) {
                        Some(val)
                    } else {
                        None
                    }
                });

                match left {
                    None => opts.retain(|it| ['|', '└', '┌'].contains(it)),
                    Some(ch) => {
                        if ch != '.' {
                            opts.retain(|it| ['-', '┐', '┘'].contains(it))
                        }
                    }
                }

                let right = get_tile(&grid, (row, col + 1)).and_then(|val| {
                    if ['-', '┘', '┐', '.'].contains(&val) {
                        Some(val)
                    } else {
                        None
                    }
                });

                match right {
                    None => opts.retain(|it| ['|', '┘', '┐'].contains(it)),
                    Some(ch) => {
                        if ch != '.' {
                            opts.retain(|it| ['-', '└', '┌'].contains(it))
                        }
                    }
                }

                if opts.len() == 1 {
                    // we found it
                    grid[row as usize][col as usize] = opts[0];
                }
            }

            hashmap.retain(|_k, opts| opts.len() > 1);

            if prev_grid == grid {
                break;
            } else {
                prev_grid = grid.clone();
            }
        }

        print_grid(&grid);

        // println!("{:?}", hashmap.get(&(1, 0)));
        // println!("{:?}", hashmap.get(&(1, 1)));
        // println!("{:?}", hashmap.get(&(2, 0)));
        // println!("{:?}", hashmap.get(&(2, 1)));

        Ok(compute_cost(&grid))
    }

    pub fn part_2(input: &str) -> Result<i32> {
        // for part 2 we do a similar appraoch

        Ok(0)
    }
}

fn print_grid(grid: &Vec<Vec<char>>) {
    for row in grid {
        for col in row {
            print!("{}", col);
        }
        println!()
    }
}

fn convert(ch: char) -> char {
    match ch {
        'L' => '└',
        '7' => '┐',
        'J' => '┘',
        'F' => '┌',
        ch => ch,
    }
}

fn parse(input: &str) -> Vec<Vec<char>> {
    input
        .lines()
        .map(|line| line.trim().chars().map(convert).collect())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_part_1() -> Result<()> {
        let input = r#"..........
        .|.F..|...
        ..|....-..
        ...L.F-..J
        L...#...-.
        .....-...|
        ..7#L..|..
        |.........
        ..||..-.-.
        .........."#;
        assert_eq!(Solution::part_1(input)?, 1853455);

        Ok(())
    }

    #[test]
    fn test_part_2() -> Result<()> {
        let input = r#""#;
        assert_eq!(Solution::part_2(input)?, 0);

        Ok(())
    }
}
