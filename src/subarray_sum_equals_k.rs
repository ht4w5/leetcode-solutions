//! 560. Subarray Sum Equals K
//! <https://leetcode.com/problems/subarray-sum-equals-k/>

struct Solution;

impl Solution {
    pub fn subarray_sum(nums: Vec<i32>, k: i32) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: nums = [1,1,1], k = 2
        // Output: 2
        assert_eq!(Solution::subarray_sum(vec![1, 1, 1], 2), 2);
    }

    #[test]
    fn example_2() {
        // Input: nums = [1,2,3], k = 3
        // Output: 2
        assert_eq!(Solution::subarray_sum(vec![1, 2, 3], 3), 2);
    }
}
