//! 238. Product of Array Except Self
//! <https://leetcode.com/problems/product-of-array-except-self/>

struct Solution;

impl Solution {
    pub fn product_except_self(nums: Vec<i32>) -> Vec<i32> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: nums = [1,2,3,4]
        // Output: [24,12,8,6]
        assert_eq!(
            Solution::product_except_self(vec![1, 2, 3, 4]),
            vec![24, 12, 8, 6]
        );
    }

    #[test]
    fn example_2() {
        // Input: nums = [-1,1,0,-3,3]
        // Output: [0,0,9,0,0]
        assert_eq!(
            Solution::product_except_self(vec![-1, 1, 0, -3, 3]),
            vec![0, 0, 9, 0, 0]
        );
    }
}
