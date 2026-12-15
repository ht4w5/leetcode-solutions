//! 238. Product of Array Except Self
//! <https://leetcode.com/problems/product-of-array-except-self/>

struct Solution;

impl Solution {
    pub fn product_except_self(nums: Vec<i32>) -> Vec<i32> {
        let mut pfx_prods = vec![0i32; nums.len() + 1];

        let mut pfx_prod = 1i32;
        pfx_prods[0] = 1;
        for (i, n) in nums.iter().copied().enumerate() {
            pfx_prod *= n;
            pfx_prods[i + 1] = pfx_prod;
        }

        let mut sfx_prod = 1i32;
        for (i, n) in nums.iter().copied().enumerate().rev() {
            pfx_prods[i + 1] = sfx_prod * pfx_prods[i];
            sfx_prod *= n;
        }

        pfx_prods.drain(..1);
        pfx_prods
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: nums = [1,2,3,4]
        // Output: [24,12,8,6]
        assert_eq!(
            Solution::product_except_self(vec![1, 2, 3, 4]),
            vec![24, 12, 8, 6]
        );
    }

    #[test]
    fn example_2() {
        // Input: nums = [-1,1,0,-3,3]
        // Output: [0,0,9,0,0]
        assert_eq!(
            Solution::product_except_self(vec![-1, 1, 0, -3, 3]),
            vec![0, 0, 9, 0, 0]
        );
    }
}
