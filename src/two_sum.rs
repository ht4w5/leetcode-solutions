//! 1. Two Sum
//! <https://leetcode.cn/problems/two-sum/>

struct Solution;

impl Solution {
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        assert!(nums.len() >= 2);
        let mut nums: Vec<(usize, i32)> = nums.into_iter().enumerate().collect();
        nums.sort_unstable();

        let mut min = nums[0].1;
        let mut max = min;

        for (_, num) in nums.iter() {
            if *num > max {
                max = *num;
            }
            if *num < min {
                min = *num;
            }
        }

        let valid_nums: Vec<(usize, i32)> = nums
            .into_iter()
            .filter(|e| e.1 + max >= target || e.1 + min <= target)
            .collect();

        for (idx_a, num_a) in valid_nums.iter() {
            for (idx_b, num_b) in valid_nums.iter() {
                if idx_a == idx_b {
                    continue;
                }

                if *num_a + *num_b == target {
                    return vec![*idx_a as i32, *idx_b as i32];
                }
            }
        }

        unreachable!();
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

    #[test]
    fn example_4() {
        let mut answer = Solution::two_sum(vec![2, 5, 5, 11], 10);
        answer.sort();
        assert_eq!(answer, vec![1, 2]);
    }
}
