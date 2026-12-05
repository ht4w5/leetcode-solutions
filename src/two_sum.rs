//! 1. Two Sum
//! <https://leetcode.cn/problems/two-sum/>

use std::collections::HashMap;

struct Solution;

impl Solution {
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        assert!(nums.len() >= 2);
        
        let mut expect_map: HashMap<i32, usize> = HashMap::with_capacity(nums.len());

        for (idx, num) in nums.iter().enumerate() {
            if let Some(expect) = expect_map.get(num) {
                return vec![idx as i32, *expect as i32];
            }

            expect_map.insert(target-*num, idx);
        }

        unreachable!();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: nums = [2,7,11,15], target = 9
        // Output: [0,1]
        // any order accepted
        let mut answer = Solution::two_sum(vec![2, 7, 11, 15], 9);
        answer.sort();
        assert_eq!(answer, vec![0, 1]);
    }

    #[test]
    fn example_2() {
        // Input: nums = [3,2,4], target = 6
        // Output: [1,2]
        // any order accepted
        let mut answer = Solution::two_sum(vec![3, 2, 4], 6);
        answer.sort();
        assert_eq!(answer, vec![1, 2]);
    }

    #[test]
    fn example_3() {
        // Input: nums = [3,3], target = 6
        // Output: [0,1]
        // any order accepted
        let mut answer = Solution::two_sum(vec![3, 3], 6);
        answer.sort();
        assert_eq!(answer, vec![0, 1]);
    }

    #[test]
    fn example_4() {
        let mut answer = Solution::two_sum(vec![2, 5, 5, 11], 10);
        answer.sort();
        assert_eq!(answer, vec![1, 2]);
    }
}
