//! 78. Subsets
//! <https://leetcode.com/problems/subsets/>

struct Solution;

impl Solution {
    pub fn subsets(nums: Vec<i32>) -> Vec<Vec<i32>> {
        todo!()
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
