//! 42. Trapping Rain Water
//! <https://leetcode.com/problems/trapping-rain-water/>

struct Solution;

impl Solution {
    pub fn trap(height: Vec<i32>) -> i32 {
        let n = height.len();
        let mut maxes = vec![0i32; n];

        // Left.
        let mut left_height = 0i32;
        let mut left_max = 0i32;
        for i in 0..n {
            left_max = left_height.max(left_max);
            maxes[i] = left_max;
            left_height = height[i];
        }

        let mut right_height = 0i32;
        let mut right_max = 0i32;
        for i in (0..n).rev() {
            right_max = right_height.max(right_max);
            maxes[i] = maxes[i].min(right_max);
            right_height = height[i];
        }

        let mut volume = 0i32;
        for i in 0..n {
            volume += (maxes[i] - height[i]).max(0);
        }
        volume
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

    #[test]
    fn example_3() {
        assert_eq!(Solution::trap(vec![4, 2, 3]), 1);
    }

    #[test]
    fn example_4() {
        assert_eq!(Solution::trap(vec![4, 2, 3, 2, 3]), 2);
    }
}
