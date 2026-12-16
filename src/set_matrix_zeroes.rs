//! 73. Set Matrix Zeroes
//! <https://leetcode.com/problems/set-matrix-zeroes/>

struct Solution;

impl Solution {
    pub fn set_zeroes(matrix: &mut Vec<Vec<i32>>) {
        let m = matrix.len();
        assert!(1 <= m);
        let n = matrix[0].len();
        assert!(1 <= n);

        let mut fill_r1 = false;
        for j in 0..n {
            if matrix[0][j] == 0 {
                fill_r1 = true
            }
        }

        for i in 1..m {
            for j in 0..n {
                if matrix[i][j] == 0 {
                    matrix[i][0] = 0;
                    matrix[0][j] = 0;
                }
            }
        }

        for i in 1..m {
            if matrix[i][0] == 0 {
                matrix[i].fill(0);
            }
        }

        for j in 0..n {
            if matrix[0][j] == 0 {
                for i in 0..m {
                    matrix[i][j] = 0;
                }
            }
        }

        if fill_r1 {
            matrix[0].fill(0);
        }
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

    #[test]
    fn example_3() {
        // Input: matrix = [[0,1,2,0],[3,4,5,2],[1,3,1,5]]
        // Output: [[0,0,0,0],[0,4,5,0],[0,3,1,0]]
        let mut matrix = vec![
            vec![-4, -2147483648, 6, -7, 0],
            vec![-8, 6, -8, -6, 0],
            vec![2147483647, 2, -9, -6, -10],
        ];
        Solution::set_zeroes(&mut matrix);
        assert_eq!(
            matrix,
            vec![
                vec![0, 0, 0, 0, 0],
                vec![0, 0, 0, 0, 0],
                vec![2147483647, 2, -9, -6, 0]
            ]
        );
    }
}
