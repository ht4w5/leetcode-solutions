//! 34. Find First and Last Position of Element in Sorted Array
//! <https://leetcode.com/problems/find-first-and-last-position-of-element-in-sorted-array/>

struct Solution;

impl Solution {
    pub fn search_range(nums: Vec<i32>, target: i32) -> Vec<i32> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: nums = [5,7,7,8,8,10], target = 8
        // Output: [3,4]
        assert_eq!(Solution::search_range(vec![5, 7, 7, 8, 8, 10], 8), vec![3, 4]);
    }

    #[test]
    fn example_2() {
        // Input: nums = [5,7,7,8,8,10], target = 6
        // Output: [-1,-1]
        assert_eq!(
            Solution::search_range(vec![5, 7, 7, 8, 8, 10], 6),
            vec![-1, -1]
        );
    }

    #[test]
    fn example_3() {
        // Input: nums = [], target = 0
        // Output: [-1,-1]
        assert_eq!(Solution::search_range(vec![], 0), vec![-1, -1]);
    }
}
