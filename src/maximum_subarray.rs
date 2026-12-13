//! 53. Maximum Subarray
//! <https://leetcode.com/problems/maximum-subarray/>

struct Solution;

impl Solution {
    pub fn max_sub_array(nums: Vec<i32>) -> i32 {
        assert!(1 <= nums.len());
        // esum[n] = max sum of sub-array ending at n.
        let mut esum = vec![0i32; nums.len()];
        // esum[n] = max(esum[n-1], nums[n]).
        // esum[0] = nums[0].
        esum[0] = nums[0];

        for i in 1..nums.len() {
            esum[i] = nums[i].max(esum[i - 1] + nums[i]);
        }

        *esum.iter().max().unwrap()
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
