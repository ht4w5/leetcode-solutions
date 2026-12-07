//! 42. Trapping Rain Water
//! <https://leetcode.com/problems/trapping-rain-water/>

struct Solution;

impl Solution {
    pub fn trap(height: Vec<i32>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: height = [0,1,0,2,1,0,1,3,2,1,2,1]
        // Output: 6
        assert_eq!(Solution::trap(vec![0, 1, 0, 2, 1, 0, 1, 3, 2, 1, 2, 1]), 6);
    }

    #[test]
    fn example_2() {
        // Input: height = [4,2,0,3,2,5]
        // Output: 9
        assert_eq!(Solution::trap(vec![4, 2, 0, 3, 2, 5]), 9);
    }
}
