//! 128. Longest Consecutive Sequence
//! <https://leetcode.cn/problems/longest-consecutive-sequence/>

struct Solution;

use std::collections::HashMap;

impl Solution {
    pub fn longest_consecutive(nums: Vec<i32>) -> i32 {
        // Number -> sequence length.
        let mut len_map: HashMap<i32, usize> = HashMap::new();
        let mut best = 0usize;

        for num in nums {
            if len_map.contains_key(&num) {
                continue;
            }

            let left_len = len_map.get(&(num - 1)).copied().unwrap_or(0);
            let right_len = len_map.get(&(num + 1)).copied().unwrap_or(0);

            let total_len = left_len + right_len + 1;

            // Update fringe.
            len_map.insert(num, total_len); // Just to occupy the spot.
            len_map.insert(num - left_len as i32, total_len);
            len_map.insert(num + right_len as i32, total_len);
            best = best.max(total_len);
        }

        best as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: nums = [100,4,200,1,3,2]
        // Output: 4
        assert_eq!(Solution::longest_consecutive(vec![100, 4, 200, 1, 3, 2]), 4);
    }

    #[test]
    fn example_2() {
        // Input: nums = [0,3,7,2,5,8,4,6,0,1]
        // Output: 9
        assert_eq!(
            Solution::longest_consecutive(vec![0, 3, 7, 2, 5, 8, 4, 6, 0, 1]),
            9
        );
    }

    #[test]
    fn example_3() {
        // Input: nums = [1,0,1,2]
        // Output: 3
        assert_eq!(Solution::longest_consecutive(vec![1, 0, 1, 2]), 3);
    }
}
