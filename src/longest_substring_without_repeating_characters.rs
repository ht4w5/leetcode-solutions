//! 3. Longest Substring Without Repeating Characters
//! <https://leetcode.com/problems/longest-substring-without-repeating-characters/>

struct Solution;

impl Solution {
    pub fn length_of_longest_substring(s: String) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: s = "abcabcbb"
        // Output: 3
        assert_eq!(
            Solution::length_of_longest_substring("abcabcbb".to_string()),
            3
        );
    }

    #[test]
    fn example_2() {
        // Input: s = "bbbbb"
        // Output: 1
        assert_eq!(Solution::length_of_longest_substring("bbbbb".to_string()), 1);
    }

    #[test]
    fn example_3() {
        // Input: s = "pwwkew"
        // Output: 3
        assert_eq!(Solution::length_of_longest_substring("pwwkew".to_string()), 3);
    }
}
