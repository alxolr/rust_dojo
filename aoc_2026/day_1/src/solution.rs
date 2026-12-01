use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

use crate::error::Result;
pub struct Solution;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum HeapEntry {
    // Variant 1: Min-heap behavior for the tuple
    Min(Reverse<usize>, u64),
    // Variant 2: Max-heap behavior for the tuple
    Max(usize, u64),
}

impl HeapEntry {
    fn value(&self) -> &u64 {
        match self {
            HeapEntry::Min(_, v) => v,
            HeapEntry::Max(_, v) => v,
        }
    }
}

impl Solution {
    pub fn part_1(input: &str) -> Result<u64> {
        Solution::solution(input, 3, false)
    }

    pub fn part_2(input: &str) -> Result<u64> {
        Solution::solution(input, 3, true)
    }

    fn solution(input: &str, count: usize, is_reverse: bool) -> Result<u64> {
        // Idea is that I count usinga hashmap, and then transform it in a priority queue
        // for part1 max heap, for part2 min heap, then take the needed elements

        let values = Solution::load(input);

        let dictionary = values.iter().fold(HashMap::new(), |mut acc, it| {
            let entry = acc.entry(it).or_insert(0);
            *entry += 1;

            acc
        });

        let mut priority: BinaryHeap<HeapEntry> = dictionary
            .into_iter()
            .map(|(k, v)| {
                if is_reverse {
                    HeapEntry::Min(Reverse(v), *k)
                } else {
                    HeapEntry::Max(v, *k)
                }
            })
            .collect();

        let answer: u64 = std::iter::from_fn(|| priority.pop()) // Actually without pop the order is not assured
            .take(count)
            .map(|v| *v.value())
            .product();

        Ok(answer)
    }

    fn load(input: &str) -> Vec<u64> {
        input
            .lines()
            .filter_map(|it| it.trim().parse::<u64>().ok())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> String {
        r#"57
        57
        55
        57
        76
        78
        57
        45
        43
        78
        43
        76
        43
        78
        57
        45
        57
        76
        43
        43
        76"#
        .to_string()
    }

    #[test]
    fn test_part_1() -> Result<()> {
        assert_eq!(Solution::part_1(&input())?, 186276);

        Ok(())
    }

    #[test]
    fn test_part_2() -> Result<()> {
        assert_eq!(Solution::part_2(&input())?, 193050);

        Ok(())
    }
}
