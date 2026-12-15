//! 73. Set Matrix Zeroes
//! <https://leetcode.com/problems/set-matrix-zeroes/>

struct Solution;

impl Solution {
    pub fn set_zeroes(matrix: &mut Vec<Vec<i32>>) {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: matrix = [[1,1,1],[1,0,1],[1,1,1]]
        // Output: [[1,0,1],[0,0,0],[1,0,1]]
        let mut matrix = vec![vec![1, 1, 1], vec![1, 0, 1], vec![1, 1, 1]];
        Solution::set_zeroes(&mut matrix);
        assert_eq!(matrix, vec![vec![1, 0, 1], vec![0, 0, 0], vec![1, 0, 1]]);
    }

    #[test]
    fn example_2() {
        // Input: matrix = [[0,1,2,0],[3,4,5,2],[1,3,1,5]]
        // Output: [[0,0,0,0],[0,4,5,0],[0,3,1,0]]
        let mut matrix = vec![vec![0, 1, 2, 0], vec![3, 4, 5, 2], vec![1, 3, 1, 5]];
        Solution::set_zeroes(&mut matrix);
        assert_eq!(
            matrix,
            vec![vec![0, 0, 0, 0], vec![0, 4, 5, 0], vec![0, 3, 1, 0]]
        );
    }
}
