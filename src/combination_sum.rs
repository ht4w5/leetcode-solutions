//! 39. Combination Sum
//! <https://leetcode.com/problems/combination-sum/>

struct Solution;

impl Solution {
    pub fn combination_sum(candidates: Vec<i32>, target: i32) -> Vec<Vec<i32>> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sorted(mut v: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        v.iter_mut().for_each(|c| c.sort());
        v.sort();
        v
    }

    #[test]
    fn example_1() {
        // Input: candidates = [2,3,6,7], target = 7
        // Output: [[2,2,3],[7]]
        // any order accepted
        assert_eq!(
            sorted(Solution::combination_sum(vec![2, 3, 6, 7], 7)),
            sorted(vec![vec![2, 2, 3], vec![7]])
        );
    }

    #[test]
    fn example_2() {
        // Input: candidates = [2,3,5], target = 8
        // Output: [[2,2,2,2],[2,3,3],[3,5]]
        // any order accepted
        assert_eq!(
            sorted(Solution::combination_sum(vec![2, 3, 5], 8)),
            sorted(vec![
                vec![2, 2, 2, 2],
                vec![2, 3, 3],
                vec![3, 5],
            ])
        );
    }

    #[test]
    fn example_3() {
        // Input: candidates = [2], target = 1
        // Output: []
        assert_eq!(
            sorted(Solution::combination_sum(vec![2], 1)),
            sorted(vec![])
        );
    }
}
