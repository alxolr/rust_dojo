use std::collections::HashMap;

use crate::error::Result;
pub struct Solution;

impl Solution {
    fn colors_map(ch: &char) -> i32 {
        match ch {
            'r' => 6,
            'o' => 5,
            'y' => 4,
            'g' => 3,
            'b' => 2,
            'v' => 1,
            _ => 0,
        }
    }

    fn distance(from: &char, to: &char) -> i32 {
        let distance = Solution::colors_map(from) - Solution::colors_map(to);
        if distance > 0 {
            distance
        } else {
            6 + distance
        }
    }

    fn parse(input: &str) -> Vec<char> {
        input.trim().chars().collect()
    }

    pub fn part_1(input: &str) -> Result<i32> {
        let result = Solution::parse(input)
            .iter()
            .fold(('r', 0), |(from, acc), to| {
                let distance = Solution::distance(&from, to);

                (*to, acc + distance)
            })
            .1;

        Ok(result)
    }

    pub fn part_2(input: &str) -> Result<i32> {
        // feels like a greedy problem
        // first stage we count the colors
        // after we try from 'r' to find the biggest value in existing colors bigger than zero
        // once we found we decrement the color count, we put the new from to be current color and cleanup the hashmap if the color is exhausted

        let mut dictionary =
            Solution::parse(input)
                .into_iter()
                .fold(HashMap::new(), |mut acc, it| {
                    let entry = acc.entry(it).or_insert(0);
                    *entry += 1;

                    acc
                });

        let mut from = 'r';
        let answer = std::iter::from_fn(|| {
            let mut max = (' ', 0);
            if dictionary.is_empty() {
                None
            } else {
                for to in dictionary.keys() {
                    // try to find the max distance from the remaining posibilities go greedy
                    let distance = Solution::distance(&from, to);

                    if distance > max.1 {
                        max.0 = *to;
                        max.1 = distance
                    }
                }

                // once we found the biggest key we decrement the count
                let entry = dictionary.entry(max.0).or_insert(0);
                *entry -= 1;

                // we cleanup if it got zero or under to not iterate it in further cases
                dictionary.retain(|_, count| *count > 0);

                from = max.0;
                Some(max.1)
            }
        })
        .sum();

        Ok(answer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_part_1() -> Result<()> {
        let scenarios = vec![
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35),
            ("obbvb", 16),
        ];

        scenarios
            .into_iter()
            .enumerate()
            .for_each(|(idx, (input, expected))| {
                let result = Solution::part_1(input).unwrap_or_default();
                assert_eq!(result, expected);
                println!("  ✓ scenario {}", idx + 1)
            });

        Ok(())
    }

    #[test]
    fn test_part_2() -> Result<()> {
        let scenarios = vec![
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ];

        scenarios
            .into_iter()
            .enumerate()
            .for_each(|(idx, (input, expected))| {
                let result = Solution::part_2(input).unwrap_or_default();
                assert_eq!(result, expected);
                println!("  ✓ scenario {}", idx + 1)
            });

        Ok(())
    }
}
