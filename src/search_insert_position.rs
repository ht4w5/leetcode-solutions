//! 35. Search Insert Position
//! <https://leetcode.com/problems/search-insert-position/>

struct Solution;

impl Solution {
    pub fn search_insert(nums: Vec<i32>, target: i32) -> i32 {
        // nums[left..right]
        let mut left = 0usize;
        let mut right = nums.len();

        while left < right {
            let mid = (left + right) / 2;

            match nums[mid].cmp(&target) {
                std::cmp::Ordering::Equal => {
                    return mid as i32;
                }
                std::cmp::Ordering::Greater => {
                    right = mid;
                    continue;
                }
                std::cmp::Ordering::Less => {
                    left = mid + 1;
                    continue;
                }
            }
        }

        left as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: nums = [1,3,5,6], target = 5
        // Output: 2
        assert_eq!(Solution::search_insert(vec![1, 3, 5, 6], 5), 2);
    }

    #[test]
    fn example_2() {
        // Input: nums = [1,3,5,6], target = 2
        // Output: 1
        assert_eq!(Solution::search_insert(vec![1, 3, 5, 6], 2), 1);
    }

    #[test]
    fn example_3() {
        // Input: nums = [1,3,5,6], target = 7
        // Output: 4
        assert_eq!(Solution::search_insert(vec![1, 3, 5, 6], 7), 4);
    }
}
