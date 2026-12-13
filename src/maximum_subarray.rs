//! 53. Maximum Subarray
//! <https://leetcode.com/problems/maximum-subarray/>

struct Solution;

impl Solution {
    pub fn max_sub_array(nums: Vec<i32>) -> i32 {
        assert!(1 <= nums.len());
        
        let mut min_pfx_sum = 0i32;
        let mut max_sum = nums[0];

        let mut pfx_sum = 0i32;
        for i in 0..nums.len() {
            let n = nums[i];
            pfx_sum += n;
            max_sum = max_sum.max(pfx_sum - min_pfx_sum);
            min_pfx_sum = min_pfx_sum.min(pfx_sum);
        }

        max_sum
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: nums = [-2,1,-3,4,-1,2,1,-5,4]
        // Output: 6
        assert_eq!(
            Solution::max_sub_array(vec![-2, 1, -3, 4, -1, 2, 1, -5, 4]),
            6
        );
    }

    #[test]
    fn example_2() {
        // Input: nums = [1]
        // Output: 1
        assert_eq!(Solution::max_sub_array(vec![1]), 1);
    }

    #[test]
    fn example_3() {
        // Input: nums = [5,4,-1,7,8]
        // Output: 23
        assert_eq!(Solution::max_sub_array(vec![5, 4, -1, 7, 8]), 23);
    }
}
