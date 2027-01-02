//! 153. Find Minimum in Rotated Sorted Array
//! <https://leetcode.com/problems/find-minimum-in-rotated-sorted-array/>

struct Solution;

impl Solution {
    pub fn find_min(nums: Vec<i32>) -> i32 {
        let offset = 'offset: {
            if nums.len() > 2 {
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

                    break 'offset 0usize;
                }

                left + 1
            } else if nums.len() == 2 && nums[0] > nums[1] {
                1usize
            } else {
                0usize
            }
        };

        nums[offset]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: nums = [3,4,5,1,2]
        // Output: 1
        assert_eq!(Solution::find_min(vec![3, 4, 5, 1, 2]), 1);
    }

    #[test]
    fn example_2() {
        // Input: nums = [4,5,6,7,0,1,2]
        // Output: 0
        assert_eq!(Solution::find_min(vec![4, 5, 6, 7, 0, 1, 2]), 0);
    }

    #[test]
    fn example_3() {
        // Input: nums = [11,13,15,17]
        // Output: 11
        assert_eq!(Solution::find_min(vec![11, 13, 15, 17]), 11);
    }
}
