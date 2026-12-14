use nom::{
    branch::alt,
    bytes::complete::tag,
    character::{
        char,
        complete::{i64 as parse_i64, line_ending, space0, space1},
    },
    combinator::opt,
    multi::separated_list0,
    sequence::{preceded, terminated},
    IResult, Parser,
};
use rayon::iter::{IntoParallelIterator, ParallelIterator};

use crate::error::Result;
pub struct Solution;

#[derive(Debug)]
enum Cmp {
    Lt,
    Gt,
}

#[derive(Debug, Eq, PartialEq, Copy, Clone)]
enum Op {
    Plus,
    Minus,
}

#[derive(Debug)]
struct Condition {
    cmp: Cmp,
    value: i64,
}

#[derive(Debug, Eq, PartialEq, Copy, Clone)]
struct Operation {
    op: Op,
    value: i64,
    rhs: bool,
}

#[derive(Debug)]
pub struct Line {
    operation: Operation,
    condition: Option<Condition>,
}

// in general we have either condition or condition with operation
impl Solution {
    fn solution(lines: &Vec<Line>, start: i64) -> Result<i64> {
        let result = lines.iter().fold(start, |mut acc, line| {
            let satisfy = match line.condition.as_ref() {
                Some(condition) => match condition.cmp {
                    Cmp::Gt => acc > condition.value,
                    Cmp::Lt => acc < condition.value,
                },
                _ => true,
            };

            let Operation { value, rhs, op } = line.operation;

            if satisfy {
                match &op {
                    Op::Plus => acc += value,
                    Op::Minus => {
                        if rhs {
                            acc = value - acc
                        } else {
                            acc -= value
                        }
                    }
                }
            }

            acc
        });

        Ok(result)
    }

    pub fn part_1(input: &str) -> Result<i64> {
        let (_, lines) = parse_lines(input)?;

        Self::solution(&lines, 2026)
    }

    pub fn part_2(input: &str) -> Result<usize> {
        let (_, lines) = parse_lines(input)?;

        // (309390566..10009390566)
        //
        // last 198209390566

        let ans = (-10892019390566..-10890019390566)
            .into_par_iter()
            .flat_map(|start| Solution::solution(&lines, start))
            .filter(|result| *result == 2026)
            .count();

        Ok(ans)
    }
}

pub fn parse_lines(input: &str) -> IResult<&str, Vec<Line>> {
    terminated(separated_list0(line_ending, parse_line), opt(line_ending)).parse(input)
}

fn parse_line(input: &str) -> IResult<&str, Line> {
    preceded(
        space0,
        (parse_operation, opt(preceded(space1, parse_condition))),
    )
    .map(|(operation, condition)| Line {
        operation,
        condition,
    })
    .parse(input)
}

fn parse_operation(input: &str) -> IResult<&str, Operation> {
    let lhs = alt((char('-').map(|_| Op::Minus), char('+').map(|_| Op::Plus)));
    let rhs = alt((char('-').map(|_| Op::Minus), char('+').map(|_| Op::Plus)));
    alt((
        preceded((tag("acc = acc"), space0), (lhs, space0, parse_i64)).map(|(op, _, value)| {
            Operation {
                op,
                value,
                rhs: false,
            }
        }),
        preceded(
            (tag("acc = "), space0),
            (parse_i64, space0, rhs, space0, tag("acc")),
        )
        .map(|(value, _, op, _, _)| Operation {
            op,
            value,
            rhs: true,
        }),
    ))
    .parse(input)
}

fn parse_condition(input: &str) -> IResult<&str, Condition> {
    let op = alt((char('<').map(|_| Cmp::Lt), char('>').map(|_| Cmp::Gt)));

    preceded(
        (tag("if"), space1, tag("acc"), space1),
        (op, space1, parse_i64),
    )
    .map(|(cmp, _, value)| Condition { cmp, value })
    .parse(input)
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_part_1() -> Result<()> {
        let input = r#"acc = acc + 48 if acc < 460
        acc = 1538 - acc
        acc = 2109 - acc if acc > 1055
        acc = acc + 513
        acc = acc + -8 if acc > 1554
        acc = 3937 - acc
        acc = 4773 - acc if acc > 2385
        acc = acc + 1 if acc > 2380
        acc = 4765 - acc if acc < 2382
        acc = acc + -1 if acc < 2384
        acc = 4769 - acc if acc < 2385
        acc = acc + -359"#;
        assert_eq!(Solution::part_1(input)?, 3545);

        Ok(())
    }

    #[test]
    fn test_part_2() -> Result<()> {
        let input = r#"acc = acc + 48 if acc < 460
        acc = 1538 - acc
        acc = 2109 - acc if acc > 1055
        acc = acc + 513
        acc = acc + -8 if acc > 1554
        acc = 3937 - acc
        acc = 4773 - acc if acc > 2385
        acc = acc + 1 if acc > 2380
        acc = 4765 - acc if acc < 2382
        acc = acc + -1 if acc < 2384
        acc = 4769 - acc if acc < 2385
        acc = acc + -359"#;
        assert_eq!(Solution::part_2(input)?, 40);

        Ok(())
    }
}
