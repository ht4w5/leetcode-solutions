//! 283. Move Zeroes
//! <https://leetcode.cn/problems/move-zeroes/>

struct Solution;

impl Solution {
    pub fn move_zeroes(nums: &mut Vec<i32>) {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: nums = [0,1,0,3,12]
        // Output: [1,3,12,0,0]
        let mut nums = vec![0, 1, 0, 3, 12];
        Solution::move_zeroes(&mut nums);
        assert_eq!(nums, vec![1, 3, 12, 0, 0]);
    }

    #[test]
    fn example_2() {
        // Input: nums = [0]
        // Output: [0]
        let mut nums = vec![0];
        Solution::move_zeroes(&mut nums);
        assert_eq!(nums, vec![0]);
    }
}
