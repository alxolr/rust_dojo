pub fn max_subarray_of_size_k(nums: &[i32], k: usize) -> i32 {
    let mut sum = nums[0..k].iter().sum::<i32>();
    let mut best_sum = sum;
    for left in k..nums.len() {
        sum += nums[left] - nums[left - k];
        best_sum = best_sum.max(sum)
    }

    best_sum
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let scenarios = vec![(([2, 1, 5, 1, 3, 2], 3), 9)];

        scenarios
            .into_iter()
            .enumerate()
            .for_each(|(idx, (input, expected))| {
                let result = max_subarray_of_size_k(&input.0, input.1);
                assert_eq!(result, expected);
                println!("  ✓ scenario {}", idx + 1)
            });
    }
}
