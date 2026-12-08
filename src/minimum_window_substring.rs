//! 76. Minimum Window Substring
//! <https://leetcode.com/problems/minimum-window-substring/>

struct Solution;

impl Solution {
    pub fn min_window(s: String, t: String) -> String {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: s = "ADOBECODEBANC", t = "ABC"
        // Output: "BANC"
        assert_eq!(
            Solution::min_window("ADOBECODEBANC".to_string(), "ABC".to_string()),
            "BANC".to_string()
        );
    }

    #[test]
    fn example_2() {
        // Input: s = "a", t = "a"
        // Output: "a"
        assert_eq!(
            Solution::min_window("a".to_string(), "a".to_string()),
            "a".to_string()
        );
    }

    #[test]
    fn example_3() {
        // Input: s = "a", t = "aa"
        // Output: ""
        assert_eq!(
            Solution::min_window("a".to_string(), "aa".to_string()),
            "".to_string()
        );
    }
}
