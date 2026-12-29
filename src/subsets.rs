//! 78. Subsets
//! <https://leetcode.com/problems/subsets/>

struct Solution;

impl Solution {
    pub fn subsets(nums: Vec<i32>) -> Vec<Vec<i32>> {
        let n = nums.len();
        let ceil = 1u32 << n;
        let mut set = Vec::with_capacity(n);
        let mut res = Vec::with_capacity(2usize.pow(n as u32));

        for i in 0..ceil {
            set.clear();
            for j in 0..n {
                if i & (1u32 << j) != 0 {
                    set.push(nums[j]);
                }
            }
            res.push(set.clone());
        }

        res
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn normalize(mut subsets: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        for subset in &mut subsets {
            subset.sort();
        }
        subsets.sort();
        subsets
    }

    #[test]
    fn example_1() {
        // Input: nums = [1,2,3]
        // Output: [[],[1],[2],[1,2],[3],[1,3],[2,3],[1,2,3]]
        // any order accepted
        let expected = vec![
            vec![],
            vec![1],
            vec![2],
            vec![1, 2],
            vec![3],
            vec![1, 3],
            vec![2, 3],
            vec![1, 2, 3],
        ];
        assert_eq!(
            normalize(Solution::subsets(vec![1, 2, 3])),
            normalize(expected)
        );
    }

    #[test]
    fn example_2() {
        // Input: nums = [0]
        // Output: [[],[0]]
        // any order accepted
        let expected = vec![vec![], vec![0]];
        assert_eq!(normalize(Solution::subsets(vec![0])), normalize(expected));
    }
}
