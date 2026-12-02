use std::collections::BTreeMap;

impl Solution {
    pub fn smallest_palindrome(s: String) -> String {
        // use a hashmap to count occurrences of letter
        // maybe use a btreemap to sort the keys right away

        // palindromic checks
        //  there should be only one letter with odd count number, two you can't make a palindrome
        //  all the other should be even
        //
        // Algorithm
        //  If we got one odd number, this letter will be fixed at the bottom
        //  All others create the new string with letter count divided by two
        //  once the word is formed concat with the reversed part of this word
        // return the output

        let dictionary: BTreeMap<char, usize> = s.chars().fold(BTreeMap::new(), |mut acc, ch| {
            let entry = acc.entry(ch).or_insert(0);
            *entry += 1;

            acc
        });

        let mut half = "".to_string();
        let mut odd_ch = None;

        for (ch, count) in dictionary {
            half.push_str(&ch.to_string().repeat(count / 2));

            if count % 2 != 0 {
                odd_ch = Some(ch);
            }
        }

        if let Some(ch) = odd_ch {
            format!("{}{}{}", half, ch, half.chars().rev().collect::<String>())
        } else {
            format!("{}{}", half, half.chars().rev().collect::<String>())
        }
    }
}

pub struct Solution;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let scenarios = vec![
            ("z".to_string(), "z".to_string()),
            ("babab".to_string(), "abbba".to_string()),
            ("daccad".to_string(), "acddca".to_string()),
            ("inini".to_string(), "inini".to_string()),
        ];

        scenarios
            .into_iter()
            .enumerate()
            .for_each(|(idx, (input, expected))| {
                let result = Solution::smallest_palindrome(input);
                assert_eq!(result, expected);
                println!("  ✓ scenario {}", idx + 1)
            });
    }
}
