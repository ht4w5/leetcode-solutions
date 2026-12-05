//! 128. Longest Consecutive Sequence
//! <https://leetcode.cn/problems/longest-consecutive-sequence/>

struct Solution;

impl Solution {
    pub fn longest_consecutive(nums: Vec<i32>) -> i32 {
        todo!();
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
