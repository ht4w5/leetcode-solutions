//! 239. Sliding Window Maximum
//! <https://leetcode.com/problems/sliding-window-maximum/>

struct Solution;

impl Solution {
    pub fn max_sliding_window(nums: Vec<i32>, k: i32) -> Vec<i32> {
        todo!()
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
