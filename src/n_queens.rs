//! 51. N-Queens
//! <https://leetcode.com/problems/n-queens/>

struct Solution;

impl Solution {
    pub fn solve_n_queens(n: i32) -> Vec<Vec<String>> {
        fn bt(first: usize, sol: &mut Vec<usize>, ret: &mut Vec<Vec<String>>) {
            if first == sol.len() {
                ret.push(build_sol(sol));
                return;
            }

            for i in first..sol.len() {
                sol.swap(i, first);
                if !has_diag(sol, first) {
                    bt(first + 1, sol, ret);
                }
                sol.swap(i, first);
            }
        }

        let mut sol: Vec<usize> = (0..n as usize).collect();
        let mut ret = Vec::new();

        bt(0, &mut sol, &mut ret);
        ret
    }
}

fn has_diag(sol: &[usize], max_x: usize) -> bool {
    let n = sol.len();
    let mut main_diag = vec![false; 2 * n - 1];
    let mut anti_diag = vec![false; 2 * n - 1];

    let main_idx = |x: usize, y: usize| -> usize { n - 1 + y - x };
    let anti_idx = |x: usize, y: usize| -> usize { x + y };

    for (x, y) in sol.iter().copied().enumerate() {
        if x > max_x {
            break;
        }
        let midx = main_idx(x, y);
        let aidx = anti_idx(x, y);
        if main_diag[midx] {
            return true;
        }
        main_diag[midx] = true;
        if anti_diag[aidx] {
            return true;
        }
        anti_diag[aidx] = true;
    }
    false
}

fn build_sol(sol: &[usize]) -> Vec<String> {
    let n = sol.len();
    let mut ret = Vec::with_capacity(n);
    for i in sol.iter().copied() {
        ret.push(build_line(n, i));
    }
    ret
}

fn build_line(n: usize, i: usize) -> String {
    let mut bytes = vec![b'.'; n];
    bytes[i] = b'Q';
    String::from_utf8_lossy_owned(bytes)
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
