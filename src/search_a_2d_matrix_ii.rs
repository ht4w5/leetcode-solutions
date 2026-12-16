//! 240. Search a 2D Matrix II
//! <https://leetcode.com/problems/search-a-2d-matrix-ii/>

struct Solution;

impl Solution {
    pub fn search_matrix(matrix: Vec<Vec<i32>>, target: i32) -> bool {
        let m = matrix.len();
        assert!(1 <= m);
        let n = matrix[0].len();
        assert!(1 <= n);

        let get_left_child = |x: usize, y: usize| -> Option<(usize, usize)> {
            if y == 0 { None } else { Some((x, y - 1)) }
        };

        let get_right_child = |x: usize, y: usize| -> Option<(usize, usize)> {
            assert!(x < m);
            if x == m - 1 { None } else { Some((x + 1, y)) }
        };

        let mut x = 0usize;
        let mut y = n - 1;

        loop {
            match matrix[x][y].cmp(&target) {
                std::cmp::Ordering::Equal => {
                    // eprintln!("found at ({x},{y})");
                    return true;
                }
                std::cmp::Ordering::Less => {
                    // eprintln!("go right at ({x},{y})");
                    if let Some(pos) = get_right_child(x, y) {
                        (x, y) = pos;
                        continue;
                    } else {
                        return false;
                    }
                }
                std::cmp::Ordering::Greater => {
                    // eprintln!("go left at ({x},{y})");
                    if let Some(pos) = get_left_child(x, y) {
                        (x, y) = pos;
                        continue;
                    } else {
                        return false;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: matrix = [[1,4,7,11,15],[2,5,8,12,19],[3,6,9,16,22],[10,13,14,17,24],[18,21,23,26,30]], target = 5
        // Output: true
        assert_eq!(
            Solution::search_matrix(
                vec![
                    vec![1, 4, 7, 11, 15],
                    vec![2, 5, 8, 12, 19],
                    vec![3, 6, 9, 16, 22],
                    vec![10, 13, 14, 17, 24],
                    vec![18, 21, 23, 26, 30],
                ],
                5
            ),
            true
        );
    }

    #[test]
    fn example_2() {
        // Input: matrix = [[1,4,7,11,15],[2,5,8,12,19],[3,6,9,16,22],[10,13,14,17,24],[18,21,23,26,30]], target = 20
        // Output: false
        assert_eq!(
            Solution::search_matrix(
                vec![
                    vec![1, 4, 7, 11, 15],
                    vec![2, 5, 8, 12, 19],
                    vec![3, 6, 9, 16, 22],
                    vec![10, 13, 14, 17, 24],
                    vec![18, 21, 23, 26, 30],
                ],
                20
            ),
            false
        );
    }
}
