//! 33. Search in Rotated Sorted Array
//! <https://leetcode.com/problems/search-in-rotated-sorted-array/>

struct Solution;

impl Solution {
    pub fn search(nums: Vec<i32>, target: i32) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: nums = [4,5,6,7,0,1,2], target = 0
        // Output: 4
        assert_eq!(Solution::search(vec![4, 5, 6, 7, 0, 1, 2], 0), 4);
    }

    #[test]
    fn example_2() {
        // Input: nums = [4,5,6,7,0,1,2], target = 3
        // Output: -1
        assert_eq!(Solution::search(vec![4, 5, 6, 7, 0, 1, 2], 3), -1);
    }

    #[test]
    fn example_3() {
        // Input: nums = [1], target = 0
        // Output: -1
        assert_eq!(Solution::search(vec![1], 0), -1);
    }
}
