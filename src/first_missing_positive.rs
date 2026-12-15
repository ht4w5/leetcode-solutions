//! 41. First Missing Positive
//! <https://leetcode.com/problems/first-missing-positive/>

struct Solution;

impl Solution {
    pub fn first_missing_positive(nums: Vec<i32>) -> i32 {
        let mut nums = nums;

        // Unmark all.
        for n in nums.iter_mut() {
            if *n < 1 {
                *n = i32::MAX;
            }
        }

        for i in 0..nums.len() {
            let n = i32_unmark(nums[i]);
            if n > nums.len() as i32 {
                continue;
            }

            i32_mark(&mut nums[n as usize - 1]);
        }

        for (i, n) in nums.iter().enumerate() {
            if !i32_is_marked(n) {
                return i as i32 + 1;
            }
        }
        return nums.len() as i32 + 1;
    }
}

fn i32_is_marked(n: &i32) -> bool {
    *n < 0
}

fn i32_mark(n: &mut i32) {
    *n |= i32::MIN;
}

fn i32_unmark(n: i32) -> i32 {
    n & !i32::MIN
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: nums = [1,2,0]
        // Output: 3
        assert_eq!(Solution::first_missing_positive(vec![1, 2, 0]), 3);
    }

    #[test]
    fn example_2() {
        // Input: nums = [3,4,-1,1]
        // Output: 2
        assert_eq!(Solution::first_missing_positive(vec![3, 4, -1, 1]), 2);
    }

    #[test]
    fn example_3() {
        // Input: nums = [7,8,9,11,12]
        // Output: 1
        assert_eq!(Solution::first_missing_positive(vec![7, 8, 9, 11, 12]), 1);
    }
}
