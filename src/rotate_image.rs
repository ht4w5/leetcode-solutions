//! 48. Rotate Image
//! <https://leetcode.com/problems/rotate-image/>

struct Solution;

impl Solution {
    pub fn rotate(matrix: &mut Vec<Vec<i32>>) {
        let n = matrix.len();
        assert!(1 <= n);
        assert!(matrix[0].len() == n);

        let mut margin = 0usize;

        loop {
            let w = n - 2 * margin;
            if w <= 1 {
                break;
            }

            for i in 0..w - 1 {
                let l = margin;
                let h = margin + w - 1;
                let mut buf = matrix[l][l + i];
                std::mem::swap(&mut buf, &mut matrix[l + i][h]);
                std::mem::swap(&mut buf, &mut matrix[h][h - i]);
                std::mem::swap(&mut buf, &mut matrix[h - i][l]);
                matrix[l][l + i] = buf;
            }

            margin += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: matrix = [[1,2,3],[4,5,6],[7,8,9]]
        // Output: [[7,4,1],[8,5,2],[9,6,3]]
        let mut matrix = vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]];
        Solution::rotate(&mut matrix);
        assert_eq!(matrix, vec![vec![7, 4, 1], vec![8, 5, 2], vec![9, 6, 3]]);
    }

    #[test]
    fn example_2() {
        // Input: matrix = [[5,1,9,11],[2,4,8,10],[13,3,6,7],[15,14,12,16]]
        // Output: [[15,13,2,5],[14,3,4,1],[12,6,8,9],[16,7,10,11]]
        let mut matrix = vec![
            vec![5, 1, 9, 11],
            vec![2, 4, 8, 10],
            vec![13, 3, 6, 7],
            vec![15, 14, 12, 16],
        ];
        Solution::rotate(&mut matrix);
        assert_eq!(
            matrix,
            vec![
                vec![15, 13, 2, 5],
                vec![14, 3, 4, 1],
                vec![12, 6, 8, 9],
                vec![16, 7, 10, 11]
            ]
        );
    }
}
