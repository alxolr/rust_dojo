impl Solution {
    pub fn min_number_of_seconds(mountain_height: i32, worker_times: Vec<i32>) -> i64 {
        // Implementation plan
        // try to utilize the ability of running all the workers in paralle by identifying how much time
        // each worker needs to work
        //
        //- create a function worker_plan(height, num_workers)-> Vec<i32>
        // The plan is to assign the most amount of time from the plan to the cheapest worker
        // Sort plans ascending
        // sort workers costs descending
        // create a function to generate the cost
        // Zip and calculate the min
        //
        let workers_plan = Self::generate_worker_plan(mountain_height, worker_times.len());
        let mut worker_times = worker_times;

        worker_times.sort();

        workers_plan
            .iter()
            .zip(worker_times.iter())
            .map(|(plan, cost)| Self::generate_cost(*plan, *cost))
            .max()
            .unwrap_or(0)
    }

    fn generate_cost(times: i32, cost: i32) -> i64 {
        let mut sum = 0i64;

        for time in 1..=times {
            sum += (cost * time) as i64;
        }

        sum
    }

    fn generate_worker_plan(height: i32, workers_count: usize) -> Vec<i32> {
        let mut plan = vec![((height as usize) / workers_count) as i32; workers_count];
        let mut remainder = (height as usize) % workers_count;

        let mut idx = 0;
        while remainder > 0 {
            plan[idx] += 1;
            idx += 1;
            remainder -= 1;
        }

        plan
    }
}

pub struct Solution;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_worker_plan_generation() {
        let scenarios = vec![((5, 3), vec![2, 2, 1]), ((7, 3), vec![3, 2, 2])];

        scenarios
            .into_iter()
            .enumerate()
            .for_each(|(idx, (input, expected))| {
                let result = Solution::generate_worker_plan(input.0, input.1);
                assert_eq!(result, expected);
                println!("  ✓ scenario {}", idx + 1)
            });
    }

    #[test]
    fn it_works() {
        let scenarios = vec![
            ((4, vec![2, 1, 1]), 3),
            ((10, vec![3, 2, 2, 4]), 12),
            ((5, vec![1, 5]), 10),
        ];

        scenarios
            .into_iter()
            .enumerate()
            .for_each(|(idx, (input, expected))| {
                let result = Solution::min_number_of_seconds(input.0, input.1);
                assert_eq!(result, expected);
                println!("  ✓ scenario {}", idx + 1)
            });
    }
}
