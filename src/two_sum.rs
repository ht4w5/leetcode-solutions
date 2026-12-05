//! 1. Two Sum
//! <https://leetcode.cn/problems/two-sum/>

struct Solution;

impl Solution {
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        assert!(nums.len() >= 2);
        let mut nums: Vec<(usize, i32)> = nums.into_iter().enumerate().collect();

        let mut front: usize = 0;
        let mut back = nums.len() - 1;

        while front + 1 < back {
            if nums[front].1 + nums[back].1 == target {
                break;
            }

            if nums[front + 1].1 - nums[front].1 > nums[back].1 - nums[back - 1].1 {
                back -= 1;
            } else {
                front += 1;
            }
        }

        assert!(nums[front].1 + nums[back].1 == target);

        vec![nums[front].0 as i32, nums[back].0 as i32]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: nums = [2,7,11,15], target = 9
        // Output: [0,1]
        // any order accepted
        let mut answer = Solution::two_sum(vec![2, 7, 11, 15], 9);
        answer.sort();
        assert_eq!(answer, vec![0, 1]);
    }

    #[test]
    fn example_2() {
        // Input: nums = [3,2,4], target = 6
        // Output: [1,2]
        // any order accepted
        let mut answer = Solution::two_sum(vec![3, 2, 4], 6);
        answer.sort();
        assert_eq!(answer, vec![1, 2]);
    }

    #[test]
    fn example_3() {
        // Input: nums = [3,3], target = 6
        // Output: [0,1]
        // any order accepted
        let mut answer = Solution::two_sum(vec![3, 3], 6);
        answer.sort();
        assert_eq!(answer, vec![0, 1]);
    }
}
