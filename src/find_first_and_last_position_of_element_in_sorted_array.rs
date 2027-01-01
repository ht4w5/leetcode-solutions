//! 34. Find First and Last Position of Element in Sorted Array
//! <https://leetcode.com/problems/find-first-and-last-position-of-element-in-sorted-array/>

struct Solution;

impl Solution {
    pub fn search_range(nums: Vec<i32>, target: i32) -> Vec<i32> {
        if nums.len() == 0 {
            return vec![-1, -1];
        }

        let Some(left) = search_left(&nums, target) else {
            return vec![-1, -1];
        };

        let Some(right) = search_right(&nums, target) else {
            return vec![-1, -1];
        };

        vec![left as i32, right as i32 - 1]
    }
}

fn search_left(nums: &Vec<i32>, target: i32) -> Option<usize> {
    // nums[left..right]
    let mut left = 0usize;
    let mut right = nums.len();

    while left < right {
        let mid = (left + right) / 2;

        match nums[mid].cmp(&target) {
            std::cmp::Ordering::Equal => {
                right = mid;
                continue;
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

    if left < nums.len() && nums[left] == target {
        Some(left)
    } else {
        None
    }
}

fn search_right(nums: &Vec<i32>, target: i32) -> Option<usize> {
    // nums[left..right]
    let mut left = 0usize;
    let mut right = nums.len();

    while left < right {
        let mid = (left + right) / 2;

        match nums[mid].cmp(&target) {
            std::cmp::Ordering::Equal => {
                left = mid + 1;
                continue;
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

    if nums[left - 1] == target {
        Some(left)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: nums = [5,7,7,8,8,10], target = 8
        // Output: [3,4]
        assert_eq!(
            Solution::search_range(vec![5, 7, 7, 8, 8, 10], 8),
            vec![3, 4]
        );
    }

    #[test]
    fn example_2() {
        // Input: nums = [5,7,7,8,8,10], target = 6
        // Output: [-1,-1]
        assert_eq!(
            Solution::search_range(vec![5, 7, 7, 8, 8, 10], 6),
            vec![-1, -1]
        );
    }

    #[test]
    fn example_3() {
        // Input: nums = [], target = 0
        // Output: [-1,-1]
        assert_eq!(Solution::search_range(vec![], 0), vec![-1, -1]);
    }

    #[test]
    fn example_4() {
        assert_eq!(Solution::search_range(vec![2, 2], 3), vec![-1, -1]);
    }

    #[test]
    fn example_5() {
        assert_eq!(Solution::search_range(vec![2, 2], 1), vec![-1, -1]);
    }
}
