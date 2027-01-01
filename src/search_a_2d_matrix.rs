//! 74. Search a 2D Matrix
//! <https://leetcode.com/problems/search-a-2d-matrix/>

struct Solution;

impl Solution {
    pub fn search_matrix(matrix: Vec<Vec<i32>>, target: i32) -> bool {
        let m = matrix.len();
        let n = matrix[0].len();

        let access = |i: usize| -> i32 { matrix[i / n][i % n] };

        let mut left = 0usize;
        let mut right = m * n;

        while left < right {
            let mid = (left + right) / 2;

            match access(mid).cmp(&target) {
                std::cmp::Ordering::Equal => {
                    return true;
                }
                std::cmp::Ordering::Greater => {
                    right = mid;
                    continue;
                }
                std::cmp::Ordering::Less => {
                    left = mid + 1;
                    continue;
                }
            }
        }

        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: matrix = [[1,3,5,7],[10,11,16,20],[23,30,34,60]], target = 3
        // Output: true
        assert_eq!(
            Solution::search_matrix(
                vec![vec![1, 3, 5, 7], vec![10, 11, 16, 20], vec![23, 30, 34, 60]],
                3
            ),
            true
        );
    }

    #[test]
    fn example_2() {
        // Input: matrix = [[1,3,5,7],[10,11,16,20],[23,30,34,60]], target = 13
        // Output: false
        assert_eq!(
            Solution::search_matrix(
                vec![vec![1, 3, 5, 7], vec![10, 11, 16, 20], vec![23, 30, 34, 60]],
                13
            ),
            false
        );
    }
}
