use nom::{
    bytes::complete::take_till1,
    character::complete::{line_ending, multispace0, space0},
    multi::separated_list1,
    sequence::{delimited, terminated},
    IResult, Parser,
};
use rayon::iter::IntoParallelIterator;
use rayon::iter::ParallelIterator;

use crate::error::Result;
pub struct Solution;

impl Solution {
    pub fn part_1(input: &str) -> Result<u64> {
        let (_, lines) = parse(input).unwrap_or_default();

        let result = lines.into_par_iter().map(min_operations).sum::<u64>();

        Ok(result)
    }

    pub fn part_2(input: &str) -> Result<u64> {
        let (_, lines) = parse(input).unwrap_or_default();
        let input = lines.join("");
        let result = min_operations(&input);

        Ok(result)
    }
}

fn parse(input: &str) -> IResult<&str, Vec<&str>> {
    terminated(
        separated_list1(
            line_ending,
            delimited(space0, take_till1(|c: char| c.is_whitespace()), space0),
        ),
        multispace0,
    )
    .parse(input)
}

fn min_operations(line: &str) -> u64 {
    // after spending tons of time coding the backtracking solution part 2 was not achievable and switched
    // to a new aproach of a bucket checking.
    // instead of generating all possible combinations and then checking which one is the minimum operations
    // the bucket works differently, it assumes a k-size pattern, and we check for inconsistencies in the barcode

    for k in 1..line.len() {
        let mut slots: Vec<&str> = vec!["?"; k];
        let mut has_solution = true;
        for id in 0..line.len() {
            let slot_position = id % k;
            let ch = &line[id..=id];

            match ch {
                "?" => {
                    // no logic, let's skip
                }
                color => match slots[slot_position] {
                    "?" => slots[slot_position] = color,
                    slot_color => {
                        if color != slot_color {
                            has_solution = false;
                            break;
                        }
                    }
                },
            }
        }

        if has_solution {
            return k as u64;
        }
    }

    line.len() as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_min_operations() -> Result<()> {
        let scenarios = vec![
            ("rgbrgbrgbrg", 3),
            ("?rv", 2),
            ("rgb", 3),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
        ];

        scenarios
            .into_iter()
            .enumerate()
            .for_each(|(idx, (input, expected))| {
                let result = min_operations(input);
                assert_eq!(result, expected);
                println!("  ✓ scenario {}", idx + 1)
            });

        Ok(())
    }

    #[test]
    fn test_part_1() -> Result<()> {
        let input = r#"rgbrgbrgbr
        ?rv
        o??v???y
        ??bg?v??
        ??b?????
        ???"#;
        assert_eq!(Solution::part_1(input)?, 16);

        Ok(())
    }

    #[test]
    fn test_part_2() -> Result<()> {
        let input = r#"rro??
        ?g
        ?g???
        ??r?????
        ??g?
        ??
        yy?v?o
        ???v
        b?g??
        ?y??v?or
        ????r?o
        ??
        ?????
        ?r??v?r"#;
        assert_eq!(Solution::part_2(input)?, 16);

        Ok(())
    }
}
