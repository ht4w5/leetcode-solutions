//! 15. 3Sum
//! <https://leetcode.cn/problems/3sum/>

struct Solution;

use std::{
    collections::{HashMap, hash_map::Entry}, vec,
};

impl Solution {
    pub fn three_sum(nums: Vec<i32>) -> Vec<Vec<i32>> {
        assert!(3 <= nums.len() && nums.len() <= 3000);

        let mut result: Vec<Vec<i32>> = Vec::new();

        for i in 0..nums.len() - 2 {
            let a = &nums[i];
            let sub_nums = &nums[i + 1..];
            let mut expect_map: HashMap<i32, i32> = HashMap::with_capacity(sub_nums.len());

            for b in sub_nums.iter() {
                if let Entry::Occupied(e) = expect_map.entry(*b) {
                    result.push(vec![*a, *b, *e.get()]);
                } else {
                    expect_map.insert(-*b - *a, *b);
                }
            }
        }

        result.iter_mut().for_each(|e| e.sort_unstable());
        result.sort_unstable();
        result.dedup();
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
