//! 560. Subarray Sum Equals K
//! <https://leetcode.com/problems/subarray-sum-equals-k/>

struct Solution;

use std::collections::HashMap;

impl Solution {
    pub fn subarray_sum(nums: Vec<i32>, k: i32) -> i32 {
        assert!(1 <= nums.len());

        // Prefix sum -> count.
        let mut pfx_map = HashMap::new();
        pfx_map.insert(0, 1);

        let mut sum = 0i32;
        let mut ans = 0i32;

        for n in nums.iter() {
            sum += *n;
            ans += pfx_map.get(&(sum - k)).copied().unwrap_or(0);
            *pfx_map.entry(sum).or_insert(0) += 1;
        }

        ans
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

    #[test]
    fn example_3() {
        assert_eq!(Solution::subarray_sum(vec![-1, -1, 1], 0), 1);
    }
}
