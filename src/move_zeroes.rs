//! 283. Move Zeroes
//! <https://leetcode.cn/problems/move-zeroes/>

struct Solution;

impl Solution {
    pub fn move_zeroes(nums: &mut Vec<i32>) {
        let mut zeros = 0usize;

        for i in 0..nums.len() {
            if nums[i] == 0 {
                zeros += 1;
                continue;
            }

            if zeros != 0 {
                nums[i-zeros] = nums[i];
            }
        }

        for i in nums.len()-zeros..nums.len() {
            nums[i] = 0;
        }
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
