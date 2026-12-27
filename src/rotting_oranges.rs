//! 994. Rotting Oranges
//! <https://leetcode.com/problems/rotting-oranges/>

struct Solution;

impl Solution {
    pub fn oranges_rotting(grid: Vec<Vec<i32>>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: grid = [[2,1,1],[1,1,0],[0,1,1]]
        // Output: 4
        assert_eq!(
            Solution::oranges_rotting(vec![vec![2, 1, 1], vec![1, 1, 0], vec![0, 1, 1]]),
            4
        );
    }

    #[test]
    fn example_2() {
        // Input: grid = [[2,1,1],[0,1,1],[1,0,1]]
        // Output: -1
        assert_eq!(
            Solution::oranges_rotting(vec![vec![2, 1, 1], vec![0, 1, 1], vec![1, 0, 1]]),
            -1
        );
    }

    #[test]
    fn example_3() {
        // Input: grid = [[0,2]]
        // Output: 0
        assert_eq!(Solution::oranges_rotting(vec![vec![0, 2]]), 0);
    }
}
