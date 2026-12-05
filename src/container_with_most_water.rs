//! 11. Container With Most Water
//! <https://leetcode.cn/problems/container-with-most-water>

struct Solution;

impl Solution {
    pub fn max_area(height: Vec<i32>) -> i32 {
        let mut max_volume = 0i32;

        let mut left = 0usize;
        let mut right = height.len() - 1;

        while left < right {
            let left_height = height[left];
            let right_height = height[right];
            max_volume = max_volume.max((right - left) as i32 * left_height.min(right_height));

            if left_height < right_height {
                left += 1;
            } else {
                right -= 1;
            }
        }

        max_volume
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: height = [1,8,6,2,5,4,8,3,7]
        // Output: 49
        assert_eq!(Solution::max_area(vec![1, 8, 6, 2, 5, 4, 8, 3, 7]), 49);
    }

    #[test]
    fn example_2() {
        // Input: height = [1,1]
        // Output: 1
        assert_eq!(Solution::max_area(vec![1, 1]), 1);
    }
}
