impl Solution {
    pub fn remove_covered_intervals(mut intervals: Vec<Vec<i32>>) -> i32 {
        // Sort intervals:
        // 1. Ascending by start time (index 0)
        // 2. Descending by end time (index 1) if start times are equal
        intervals.sort_by(|a, b| {
            if a[0] == b[0] {
                b[1].cmp(&a[1])
            } else {
                a[0].cmp(&b[0])
            }
        });

        let mut count = 0;
        let mut prev_end = 0;

        for interval in &intervals {
            let end = interval[1];

            // If the current interval's end is greater than the previous interval's end,
            // it means it is not covered by the previous interval.
            if end > prev_end {
                count += 1;
                prev_end = end;
            }
        }

        count
    }
}

pub struct Solution;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let scenarios = vec![
            (vec![vec![1, 4], vec![3, 6], vec![2, 8]], 2),
            (vec![vec![1, 4], vec![2, 3]], 1),
            (vec![vec![1, 3], vec![4, 6], vec![7, 8]], 3),
            (vec![vec![0, 10], vec![5, 12]], 2),
            (vec![vec![1, 2], vec![1, 4], vec![3, 4]], 1),
            (
                vec![
                    vec![34335, 39239],
                    vec![15875, 91969],
                    vec![29673, 66453],
                    vec![53548, 69161],
                    vec![40618, 93111],
                ],
                2,
            ),
        ];

        scenarios
            .into_iter()
            .enumerate()
            .for_each(|(idx, (input, expected))| {
                let result = Solution::remove_covered_intervals(input);
                assert_eq!(result, expected);
                println!("  ✓ scenario {}", idx + 1)
            });
    }
}
