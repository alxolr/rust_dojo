impl Solution {
    pub fn minimum_pushes(word: String) -> i32 {
        1
    }
}

pub struct Solution;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let scenarios = vec![
            ("abcde".to_string(), 5),
            ("xyzxyzxyzxyz".to_string(), 12),
            ("aabbccddeeffgghhiiiiii".to_string(), 24),
        ];

        scenarios
            .into_iter()
            .enumerate()
            .for_each(|(idx, (input, expected))| {
                let result = Solution::minimum_pushes(input);
                assert_eq!(result, expected);
                println!("  ✓ scenario {}", idx + 1)
            });
    }
}
