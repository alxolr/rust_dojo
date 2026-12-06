use std::collections::HashSet;

use crate::error::Result;
pub struct Solution;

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
    curr: &mut Vec<&'a str>,
    solutions: &mut Vec<Vec<&'a str>>,
    options: &Vec<&'a str>,
) {
    // that's a valid solution
    solutions.push(curr.to_vec());

    if curr_depth == depth {
        return;
    }

    for opt in options {
        curr.push(opt);
        backtrack(curr_depth + 1, depth, curr, solutions, options);
        curr.pop();
    }
}

fn backtrack_part2<'a>(
    curr: &mut Vec<&'a str>,
    solutions: &mut HashSet<u64>,
    options: &Vec<&'a str>,
) {
    let digits = process(curr);
    if digits.to_string().len() > 4 || solutions.contains(&digits) {
        return;
    }

    solutions.insert(digits);

    for opt in options {
        curr.push(opt);
        backtrack_part2(curr, solutions, options);
        curr.pop();
    }
}

fn parse(input: &str) -> Vec<&str> {
    input.split_ascii_whitespace().collect()
}

fn process(ops: &Vec<&str>) -> u64 {
    let mut state = 0;

    for op in ops {
        let cleaned = op.replace("[", "").replace("]", "");
        match &cleaned {
            item if cleaned.len() == 1 => state = append(state, item.parse::<u64>().unwrap_or(0)), // append logic
            _ if cleaned.contains("/") => {
                let num = (&cleaned[1..]).parse::<u64>().unwrap_or(0);
                state = div(state, num);
            }
            _ if cleaned.contains("*") => {
                let num = (&cleaned[1..]).parse::<u64>().unwrap_or(0);
                state = mul(state, num);
            }
            _ if cleaned.contains("->") => {
                let from = (&cleaned[0..1]).parse::<u64>().unwrap_or(0);
                let to = (&cleaned[3..]).parse::<u64>().unwrap_or(0);

                state = replace(state, from, to)
            }
            _ if cleaned.contains("oct") => state = octal(state),
            _ if cleaned.contains("bksp") => state = backspace(state),
            _ => {}
        }
    }

    state
}

impl Solution {
    pub fn part_1(input: &str) -> Result<u64> {
        let options = parse(input);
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
        let options = parse(input);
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
