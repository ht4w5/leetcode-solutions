//! 131. Palindrome Partitioning
//! <https://leetcode.com/problems/palindrome-partitioning/>

struct Solution;

impl Solution {
    pub fn partition(s: String) -> Vec<Vec<String>> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sorted(mut v: Vec<Vec<String>>) -> Vec<Vec<String>> {
        v.sort();
        v
    }

    #[test]
    fn example_1() {
        // Input: s = "aab"
        // Output: [["a","a","b"],["aa","b"]]
        // any order accepted
        assert_eq!(
            sorted(Solution::partition("aab".to_string())),
            sorted(vec![
                vec!["a".to_string(), "a".to_string(), "b".to_string()],
                vec!["aa".to_string(), "b".to_string()],
            ])
        );
    }

    #[test]
    fn example_2() {
        // Input: s = "a"
        // Output: [["a"]]
        assert_eq!(
            sorted(Solution::partition("a".to_string())),
            sorted(vec![vec!["a".to_string()]])
        );
    }
}
