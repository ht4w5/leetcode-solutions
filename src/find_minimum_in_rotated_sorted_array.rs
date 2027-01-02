//! 153. Find Minimum in Rotated Sorted Array
//! <https://leetcode.com/problems/find-minimum-in-rotated-sorted-array/>

struct Solution;

impl Solution {
    pub fn find_min(nums: Vec<i32>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: nums = [3,4,5,1,2]
        // Output: 1
        assert_eq!(Solution::find_min(vec![3, 4, 5, 1, 2]), 1);
    }

    #[test]
    fn example_2() {
        // Input: nums = [4,5,6,7,0,1,2]
        // Output: 0
        assert_eq!(Solution::find_min(vec![4, 5, 6, 7, 0, 1, 2]), 0);
    }

    #[test]
    fn example_3() {
        // Input: nums = [11,13,15,17]
        // Output: 11
        assert_eq!(Solution::find_min(vec![11, 13, 15, 17]), 11);
    }
}
