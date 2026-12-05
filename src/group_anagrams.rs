//! 49. Group Anagrams
//! <https://leetcode.cn/problems/group-anagrams>

struct Solution;

impl Solution {
    pub fn group_anagrams(strs: Vec<String>) -> Vec<Vec<String>> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Order-insensitive comparison: groups may come back in any order,
    /// and the strings within each group may be in any order.
    fn normalize(mut groups: Vec<Vec<String>>) -> Vec<Vec<String>> {
        for group in &mut groups {
            group.sort();
        }
        groups.sort();
        groups
    }

    #[test]
    fn example_1() {
        // Input: strs = ["eat","tea","tan","ate","nat","bat"]
        // Output: [["bat"],["nat","tan"],["ate","eat","tea"]]
        // any order accepted
        let strs = ["eat", "tea", "tan", "ate", "nat", "bat"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let expected = vec![
            vec!["bat".to_string()],
            vec!["nat".to_string(), "tan".to_string()],
            vec!["ate".to_string(), "eat".to_string(), "tea".to_string()],
        ];
        assert_eq!(normalize(Solution::group_anagrams(strs)), normalize(expected));
    }

    #[test]
    fn example_2() {
        // Input: strs = [""]
        // Output: [[""]]
        // any order accepted
        let strs = vec!["".to_string()];
        let expected = vec![vec!["".to_string()]];
        assert_eq!(normalize(Solution::group_anagrams(strs)), normalize(expected));
    }

    #[test]
    fn example_3() {
        // Input: strs = ["a"]
        // Output: [["a"]]
        // any order accepted
        let strs = vec!["a".to_string()];
        let expected = vec![vec!["a".to_string()]];
        assert_eq!(normalize(Solution::group_anagrams(strs)), normalize(expected));
    }
}
