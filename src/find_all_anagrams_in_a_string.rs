//! 438. Find All Anagrams in a String
//! <https://leetcode.com/problems/find-all-anagrams-in-a-string/>

struct Solution;

impl Solution {
    pub fn find_anagrams(s: String, p: String) -> Vec<i32> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: s = "cbaebabacd", p = "abc"
        // Output: [0,6]
        // any order accepted
        let mut result = Solution::find_anagrams("cbaebabacd".to_string(), "abc".to_string());
        result.sort();
        assert_eq!(result, vec![0, 6]);
    }

    #[test]
    fn example_2() {
        // Input: s = "abab", p = "ab"
        // Output: [0,1,2]
        // any order accepted
        let mut result = Solution::find_anagrams("abab".to_string(), "ab".to_string());
        result.sort();
        assert_eq!(result, vec![0, 1, 2]);
    }
}
