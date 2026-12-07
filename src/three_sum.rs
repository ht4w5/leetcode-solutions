//! 15. 3Sum
//! <https://leetcode.cn/problems/3sum/>

struct Solution;

use std::vec;

impl Solution {
    pub fn three_sum(nums: Vec<i32>) -> Vec<Vec<i32>> {
        assert!(3 <= nums.len() && nums.len() <= 3000);

        let mut nums = nums.clone();
        nums.sort_unstable();
        let mut result: Vec<Vec<i32>> = Vec::new();

        for i in 0..nums.len() {
            let a = &nums[i];
            if i > 0 && *a == nums[i - 1] {
                continue;
            }

            let mut right_idx = nums.len() - 1;

            for left_idx in i + 1..nums.len() {
                let b = &nums[left_idx];
                if left_idx > i + 1 && *b == nums[left_idx - 1] {
                    continue;
                }

                while left_idx < right_idx && nums[left_idx] + nums[right_idx] > -*a {
                    right_idx -= 1;
                }

                if left_idx == right_idx {
                    break;
                }

                if nums[left_idx] + nums[right_idx] == -*a {
                    result.push(vec![*a, nums[left_idx], nums[right_idx]]);
                }
            }
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: nums = [-1,0,1,2,-1,-4]
        // Output: [[-1,-1,2],[-1,0,1]]
        // any order accepted
        let mut answer = Solution::three_sum(vec![-1, 0, 1, 2, -1, -4]);
        for triplet in &mut answer {
            triplet.sort();
        }
        answer.sort();
        let mut expected = vec![vec![-1, -1, 2], vec![-1, 0, 1]];
        for triplet in &mut expected {
            triplet.sort();
        }
        expected.sort();
        assert_eq!(answer, expected);
    }

    #[test]
    fn example_2() {
        // Input: nums = [0,1,1]
        // Output: []
        assert_eq!(Solution::three_sum(vec![0, 1, 1]), Vec::<Vec<i32>>::new());
    }

    #[test]
    fn example_3() {
        // Input: nums = [0,0,0]
        // Output: [[0,0,0]]
        assert_eq!(Solution::three_sum(vec![0, 0, 0]), vec![vec![0, 0, 0]]);
    }
}
