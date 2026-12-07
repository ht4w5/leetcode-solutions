//! 560. Subarray Sum Equals K
//! <https://leetcode.com/problems/subarray-sum-equals-k/>

struct Solution;

impl Solution {
    pub fn subarray_sum(nums: Vec<i32>, k: i32) -> i32 {
        assert!(nums.len() >= 1);
        let mut pfx_sum = Vec::with_capacity(nums.len());
        let mut answer = 0i32;

        let mut sum = 0i32;
        for n in nums.iter() {
            sum += *n;
            pfx_sum.push(sum);

            if sum == k {
                answer += 1;
            }
        }

        let mut delta = 0i32;
        for i in 0..nums.len() - 1 {
            delta -= nums[i];
            for j in i + 1..pfx_sum.len() {
                if pfx_sum[j] + delta == k {
                    answer += 1;
                }
            }
        }

        answer
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: nums = [1,1,1], k = 2
        // Output: 2
        assert_eq!(Solution::subarray_sum(vec![1, 1, 1], 2), 2);
    }

    #[test]
    fn example_2() {
        // Input: nums = [1,2,3], k = 3
        // Output: 2
        assert_eq!(Solution::subarray_sum(vec![1, 2, 3], 3), 2);
    }

    #[test]
    fn example_3() {
        assert_eq!(Solution::subarray_sum(vec![-1, -1, 1], 0), 1);
    }
}
