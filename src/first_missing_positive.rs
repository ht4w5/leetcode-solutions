//! 41. First Missing Positive
//! <https://leetcode.com/problems/first-missing-positive/>

struct Solution;

impl Solution {
    pub fn first_missing_positive(nums: Vec<i32>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: nums = [1,2,0]
        // Output: 3
        assert_eq!(Solution::first_missing_positive(vec![1, 2, 0]), 3);
    }

    #[test]
    fn example_2() {
        // Input: nums = [3,4,-1,1]
        // Output: 2
        assert_eq!(Solution::first_missing_positive(vec![3, 4, -1, 1]), 2);
    }

    #[test]
    fn example_3() {
        // Input: nums = [7,8,9,11,12]
        // Output: 1
        assert_eq!(Solution::first_missing_positive(vec![7, 8, 9, 11, 12]), 1);
    }
}
