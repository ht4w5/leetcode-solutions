//! 51. N-Queens
//! <https://leetcode.com/problems/n-queens/>

struct Solution;

impl Solution {
    pub fn solve_n_queens(n: i32) -> Vec<Vec<String>> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: n = 4
        // Output: [[".Q..","...Q","Q...","..Q."],["..Q.","Q...","...Q",".Q.."]]
        // any order accepted
        let mut actual = Solution::solve_n_queens(4);
        actual.sort();
        let mut expected = vec![
            vec![
                ".Q..".to_string(),
                "...Q".to_string(),
                "Q...".to_string(),
                "..Q.".to_string(),
            ],
            vec![
                "..Q.".to_string(),
                "Q...".to_string(),
                "...Q".to_string(),
                ".Q..".to_string(),
            ],
        ];
        expected.sort();
        assert_eq!(actual, expected);
    }

    #[test]
    fn example_2() {
        // Input: n = 1
        // Output: [["Q"]]
        // any order accepted
        let mut actual = Solution::solve_n_queens(1);
        actual.sort();
        let mut expected = vec![vec!["Q".to_string()]];
        expected.sort();
        assert_eq!(actual, expected);
    }
}
