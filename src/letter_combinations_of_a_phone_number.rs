//! 17. Letter Combinations of a Phone Number
//! <https://leetcode.com/problems/letter-combinations-of-a-phone-number/>

struct Solution;

impl Solution {
    pub fn letter_combinations(digits: String) -> Vec<String> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: digits = "23"
        // Output: ["ad","ae","af","bd","be","bf","cd","ce","cf"]
        // any order accepted
        let mut actual = Solution::letter_combinations("23".to_string());
        actual.sort();
        let mut expected = vec![
            "ad", "ae", "af", "bd", "be", "bf", "cd", "ce", "cf",
        ]
        .into_iter()
        .map(String::from)
        .collect::<Vec<_>>();
        expected.sort();
        assert_eq!(actual, expected);
    }

    #[test]
    fn example_2() {
        // Input: digits = "2"
        // Output: ["a","b","c"]
        // any order accepted
        let mut actual = Solution::letter_combinations("2".to_string());
        actual.sort();
        let mut expected = vec!["a", "b", "c"]
            .into_iter()
            .map(String::from)
            .collect::<Vec<_>>();
        expected.sort();
        assert_eq!(actual, expected);
    }
}
