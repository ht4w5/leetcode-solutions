//! 33. Search in Rotated Sorted Array
//! <https://leetcode.com/problems/search-in-rotated-sorted-array/>

struct Solution;

impl Solution {
    pub fn search(nums: Vec<i32>, target: i32) -> i32 {
        let offset = 'offset: {
            if nums.len() > 2 {
                // Find offset first.
                let mut left = 0usize;
                let mut right = nums.len();

                while right - left > 2 {
                    let mid = (left + right) / 2;

                    if nums[left] > nums[mid] {
                        right = mid + 1;
                        continue;
                    }

                    if nums[mid] > nums[right - 1] {
                        left = mid;
                        continue;
                    }

                    break 'offset 0;
                }
                nums.len() + 1 - right
            } else if nums.len() == 2 && nums[0] > nums[1] {
                1
            } else {
                0
            }
        };
        let idx = |i: usize| -> usize { (i + nums.len() - offset) % nums.len() };

        // nums[left..right]
        let mut left = 0usize;
        let mut right = nums.len();

        while left < right {
            let mid = (left + right) / 2;
            let i = idx(mid);

            match nums[i].cmp(&target) {
                std::cmp::Ordering::Equal => {
                    return i as i32;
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

        -1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: nums = [4,5,6,7,0,1,2], target = 0
        // Output: 4
        assert_eq!(Solution::search(vec![4, 5, 6, 7, 0, 1, 2], 0), 4);
    }

    #[test]
    fn example_2() {
        // Input: nums = [4,5,6,7,0,1,2], target = 3
        // Output: -1
        assert_eq!(Solution::search(vec![4, 5, 6, 7, 0, 1, 2], 3), -1);
    }

    #[test]
    fn example_3() {
        // Input: nums = [1], target = 0
        // Output: -1
        assert_eq!(Solution::search(vec![1], 0), -1);
    }

    #[test]
    fn example_4() {
        assert_eq!(Solution::search(vec![3, 1], 3), 0);
    }

    #[test]
    fn example_5() {
        assert_eq!(Solution::search(vec![1, 2, 3, 4, 5], 3), 2);
    }

    #[test]
    fn example_6() {
        assert_eq!(Solution::search(vec![5, 1, 3], 5), 0);
    }
}
