const MOD: u64 = 1_000_000_007;

impl Solution {
    pub fn sum_and_multiply(s: String, queries: Vec<Vec<i32>>) -> Vec<i32> {
        queries
            .iter()
            .map(|query| Solution::sum_and_multiply_range(&s, query[0] as usize, query[1] as usize))
            .collect::<Vec<_>>()
    }

    fn sum_and_multiply_range(s: &str, left: usize, right: usize) -> i32 {
        let concatenated = s[left..=right]
            .chars()
            .filter(|ch| ch.is_digit(10) && *ch != '0')
            .collect::<String>();

        if concatenated.is_empty() {
            return 0;
        }

        let digit_sum: u32 = concatenated.chars().filter_map(|c| c.to_digit(10)).sum();

        // Calculate the result by multiplying each character value with digit sum and taking modulo
        let mut num_mod = 1u64;

        for ch in concatenated.chars() {
            if let Some(digit) = ch.to_digit(10) {
                num_mod *= digit as u64;
                num_mod %= MOD as u64;
            }
        }

        (digit_sum as u64 * num_mod % MOD as u64) as i32
    }
}

pub struct Solution;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let scenarios = vec![
            (
                (
                    "10203004".to_string(),
                    vec![vec![0, 7], vec![1, 3], vec![4, 6]],
                ),
                vec![12340, 4, 9],
            ),
            (
                ("1000".to_string(), vec![vec![0, 3], vec![1, 1]]),
                vec![1, 0],
            ),
            (
                ("9876543210".to_string(), vec![vec![0, 9]]),
                vec![444444137],
            ),
        ];

        scenarios
            .into_iter()
            .enumerate()
            .for_each(|(idx, (input, expected))| {
                let result = Solution::sum_and_multiply(input.0, input.1);
                assert_eq!(result, expected);
                println!("  ✓ scenario {}", idx + 1)
            });
    }
}
