//! 239. Sliding Window Maximum
//! <https://leetcode.com/problems/sliding-window-maximum/>

struct Solution;

use std::collections::VecDeque;

impl Solution {
    pub fn max_sliding_window(nums: Vec<i32>, k: i32) -> Vec<i32> {
        assert!(1 <= k && k as usize <= nums.len());
        let mut window: VecDeque<usize> = VecDeque::new();
        let mut ans = Vec::with_capacity(nums.len() - k as usize + 1);

        for i in 0..k as usize {
            while let Some(_) = window.pop_back_if(|x| nums[*x] <= nums[i]) {}
            window.push_back(i);
        }

        ans.push(nums[*window.front().unwrap()]);

        for i in k as usize..nums.len() {
            while let Some(_) = window.pop_back_if(|x| nums[*x] <= nums[i]) {}
            window.push_back(i);
            while let Some(_) = window.pop_front_if(|x| *x <= i - k as usize) {}
            ans.push(nums[*window.front().unwrap()]);
        }

        ans
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: nums = [1,3,-1,-3,5,3,6,7], k = 3
        // Output: [3,3,5,5,6,7]
        assert_eq!(
            Solution::max_sliding_window(vec![1, 3, -1, -3, 5, 3, 6, 7], 3),
            vec![3, 3, 5, 5, 6, 7]
        );
    }

    #[test]
    fn example_2() {
        // Input: nums = [1], k = 1
        // Output: [1]
        assert_eq!(Solution::max_sliding_window(vec![1], 1), vec![1]);
    }
}
