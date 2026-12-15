use std::collections::HashSet;

use nom::{
    branch::alt,
    bytes::complete::tag,
    character::complete::{char, multispace0, space0, u64 as parse_u64},
    multi::separated_list0,
    sequence::{delimited, preceded, separated_pair, terminated},
    IResult, Parser,
};

use crate::error::Result;
pub struct Solution;

#[derive(Debug, Clone)]
enum Op {
    Append(u64),
    Octal,
    Div(u64),
    Backspace,
    Mul(u64),
    Replace((u64, u64)),
}

fn parse_op(input: &str) -> IResult<&str, Op> {
    delimited(
        char('['),
        alt((
            preceded(char('*'), parse_u64).map(Op::Mul),
            preceded(char('/'), parse_u64).map(Op::Div),
            separated_pair(parse_u64, tag("->"), parse_u64).map(Op::Replace),
            parse_u64.map(Op::Append),
            tag("bksp").map(|_| Op::Backspace),
            tag("oct").map(|_| Op::Octal),
        )),
        char(']'),
    )
    .parse(input)
}

fn parse(input: &str) -> IResult<&str, Vec<Op>> {
    terminated(
        separated_list0(space0, delimited(space0, parse_op, space0)),
        multispace0,
    )
    .parse(input)
}

fn append(state: u64, num: u64) -> u64 {
    state * 10 + num
}

fn mul(state: u64, num: u64) -> u64 {
    state * num
}

fn div(state: u64, num: u64) -> u64 {
    state / num
}

fn replace(state: u64, from: u64, to: u64) -> u64 {
    state
        .to_string()
        .replace(&from.to_string(), &to.to_string())
        .parse::<u64>()
        .unwrap_or(0)
}

fn backspace(state: u64) -> u64 {
    let state = state.to_string();

    if state.len() == 1 {
        return 0;
    }

    let without_last = &state[..state.len() - 1];
    without_last.parse().unwrap_or(0)
}

fn octal(state: u64) -> u64 {
    format!("{:o}", state).parse::<u64>().unwrap_or(0)
}

fn backtrack<'a>(
    curr_depth: usize,
    depth: usize,
    curr: &mut Vec<Op>,
    solutions: &mut Vec<Vec<Op>>,
    options: &Vec<Op>,
) {
    // that's a valid solution
    solutions.push(curr.clone());

    if curr_depth == depth {
        return;
    }

    for opt in options {
        curr.push(opt.clone());
        backtrack(curr_depth + 1, depth, curr, solutions, options);
        curr.pop();
    }
}

fn backtrack_part2<'a>(curr: &mut Vec<Op>, solutions: &mut HashSet<u64>, options: &Vec<Op>) {
    let digits = process(curr);
    if digits.to_string().len() > 4 || solutions.contains(&digits) {
        return;
    }

    solutions.insert(digits);

    for opt in options {
        curr.push(opt.clone());
        backtrack_part2(curr, solutions, options);
        curr.pop();
    }
}

fn process(ops: &Vec<Op>) -> u64 {
    ops.into_iter().fold(0, |mut state, op| {
        match op {
            Op::Append(num) => state = append(state, *num),
            Op::Octal => state = octal(state),
            Op::Div(num) => state = div(state, *num),
            Op::Backspace => state = backspace(state),
            Op::Mul(num) => state = mul(state, *num),
            Op::Replace((from, to)) => state = replace(state, *from, *to),
        }

        state
    })
}

impl Solution {
    pub fn part_1(input: &str) -> Result<u64> {
        let (_, options) = parse(input).unwrap_or_default();

        let mut solutions = Vec::new();
        backtrack(0, 3, &mut Vec::new(), &mut solutions, &options);

        let result = solutions
            .iter()
            .map(process)
            .collect::<HashSet<u64>>()
            .into_iter()
            .sum::<u64>();

        Ok(result)
    }

    pub fn part_2(input: &str) -> Result<u64> {
        let (_, options) = parse(input).unwrap_or_default();
        let mut solutions = HashSet::new();
        backtrack_part2(&mut Vec::new(), &mut solutions, &options);

        let result = solutions.iter().sum::<u64>();

        Ok(result)
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_octal() {
        assert_eq!(octal(123), 173);
        assert_eq!(octal(173), 255);
    }

    #[test]
    fn test_part_1() -> Result<()> {
        let input = r#"[9] [*9] [/2] [1->9] [oct] [bksp]"#;
        assert_eq!(Solution::part_1(input)?, 4268);

        Ok(())
    }

    #[test]
    fn test_part_2() -> Result<()> {
        let input = r#"[9] [*9] [/2] [1->9] [oct] [bksp]"#;
        assert_eq!(Solution::part_2(input)?, 35332647);

        Ok(())
    }
}
