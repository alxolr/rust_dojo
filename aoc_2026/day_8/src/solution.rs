use nom::{
    bytes::complete::tag,
    character::complete::{alpha1, digit1, multispace0},
    combinator::map_res,
    sequence::{delimited, preceded},
    IResult, Parser,
};

use crate::error::Result;
pub struct Solution;

#[derive(Debug)]
struct Input {
    seed: String,
    pass_start: usize,
    pass_len: usize,
}

fn number(input: &str) -> IResult<&str, usize> {
    map_res(digit1, str::parse).parse(input)
}

// "<label><value>" with surrounding whitespace/newlines ignored
fn labeled<'a, O>(
    label: &'static str,
    value: impl Parser<&'a str, Output = O, Error = nom::error::Error<&'a str>>,
) -> impl Parser<&'a str, Output = O, Error = nom::error::Error<&'a str>> {
    delimited(multispace0, preceded(tag(label), value), multispace0)
}

fn parse(input: &str) -> IResult<&str, Input> {
    (
        labeled("Seed: ", alpha1),
        labeled("Password start: ", number),
        labeled("Password length: ", number),
    )
        .map(|(seed, pass_start, pass_len)| Input {
            seed: seed.to_string(),
            pass_start,
            pass_len,
        })
        .parse(input)
}

fn rev(input: &str) -> String {
    input.chars().rev().collect::<String>()
}

impl Solution {
    pub fn part_1(input: &str) -> Result<String> {
        let (_, input) = parse(input)?;

        let mut workable = input.seed;
        let mut step = 0;

        loop {
            if workable.len() >= input.pass_start + input.pass_len {
                break;
            }

            let slice = rev(&workable[step..(step + step + 1)]);
            workable.push_str(&slice);

            step += 1;
        }

        let password = &workable[input.pass_start - 1..(input.pass_start + input.pass_len) - 1];

        Ok(password.to_string())
    }

    pub fn part_2(_input: &str) -> Result<String> {
        Ok("0".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_part_1() -> Result<()> {
        let input = r#"Seed: abcde
        Password start: 60
        Password length: 8"#;
        assert_eq!(Solution::part_1(input)?, "dceacbed");

        Ok(())
    }

    #[test]
    fn test_part_2() -> Result<()> {
        let input = r#"Seed: abcde
        Password start: 60
        Password length: 8"#;
        assert_eq!(Solution::part_2(input)?, "edebcaac");

        Ok(())
    }
}
