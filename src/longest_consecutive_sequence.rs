//! 128. Longest Consecutive Sequence
//! <https://leetcode.cn/problems/longest-consecutive-sequence/>

struct Solution;

use std::collections::HashSet;

impl Solution {
    pub fn longest_consecutive(nums: Vec<i32>) -> i32 {
        let nums = nums.into_iter().collect::<HashSet<i32>>();

        let mut max_len = 0i32;

        for num in nums.iter() {
            if nums.contains(&(num - 1)) {
                continue;
            }

            let mut len = 0i32;
            while nums.contains(&(*num + len)) {
                len += 1;
            }

            max_len = max_len.max(len);

            if max_len >= nums.len() as i32 / 2 {
                return max_len;
            }
        }

        max_len
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: nums = [100,4,200,1,3,2]
        // Output: 4
        assert_eq!(Solution::longest_consecutive(vec![100, 4, 200, 1, 3, 2]), 4);
    }

    #[test]
    fn example_2() {
        // Input: nums = [0,3,7,2,5,8,4,6,0,1]
        // Output: 9
        assert_eq!(
            Solution::longest_consecutive(vec![0, 3, 7, 2, 5, 8, 4, 6, 0, 1]),
            9
        );
    }

    #[test]
    fn example_3() {
        // Input: nums = [1,0,1,2]
        // Output: 3
        assert_eq!(Solution::longest_consecutive(vec![1, 0, 1, 2]), 3);
    }
}
