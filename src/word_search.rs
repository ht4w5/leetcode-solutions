//! 79. Word Search
//! <https://leetcode.com/problems/word-search/>

struct Solution;

impl Solution {
    pub fn exist(board: Vec<Vec<char>>, word: String) -> bool {
        fn bt(
            board: &Vec<Vec<char>>,
            used: &mut Vec<Vec<bool>>,
            rem: &[u8],
            x: usize,
            y: usize,
        ) -> bool {
            if rem.len() == 0 {
                return true;
            }
            if used[x][y] {
                return false;
            }
            if board[x][y] as u8 != rem[0] {
                return false;
            }
            used[x][y] = true;

            let rem = &rem[1..];
            if x != 0 {
                let x = x - 1;
                if bt(board, used, rem, x, y) {
                    return true;
                }
            }
            if y != 0 {
                let y = y - 1;
                if bt(board, used, rem, x, y) {
                    return true;
                }
            }
            if x != board.len() - 1 {
                let x = x + 1;
                if bt(board, used, rem, x, y) {
                    return true;
                }
            }
            if y != board[0].len() - 1 {
                let y = y + 1;
                if bt(board, used, rem, x, y) {
                    return true;
                }
            }

            used[x][y] = false;
            false
        }

        if board.len() == 1 && board[0].len() == 1 {
            return word.len() == 1 && word.into_bytes()[0] == board[0][0] as u8;
        }

        if word.len() > board.len() * board[0].len() {
            return false;
        }

        fn ch_idx(ch: u8) -> usize {
            if ch.is_ascii_lowercase() {
                (ch - b'a') as usize
            } else if ch.is_ascii_uppercase() {
                (ch - b'A') as usize
            } else {
                unreachable!();
            }
        }
        let mut board_freq = vec![0usize; 52];
        let mut word_freq = vec![0usize; 52];

        for x in 0..board.len() {
            for y in 0..board[0].len() {
                board_freq[ch_idx(board[x][y] as u8)] += 1;
            }
        }

        for ch in word.bytes() {
            word_freq[ch_idx(ch)] += 1;
        }

        for i in 0..52 {
            if word_freq[i] > board_freq[i] {
                return false;
            }
        }

        let mut used = vec![vec![false; board[0].len()]; board.len()];
        let rem: Vec<u8> = word.bytes().collect();

        for x in 0..board.len() {
            for y in 0..board[0].len() {
                if bt(&board, &mut used, &rem, x, y) {
                    return true;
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
        // Input: board = [["A","B","C","E"],["S","F","C","S"],["A","D","E","E"]], word = "ABCCED"
        // Output: true
        assert_eq!(
            Solution::exist(
                vec![
                    vec!['A', 'B', 'C', 'E'],
                    vec!['S', 'F', 'C', 'S'],
                    vec!['A', 'D', 'E', 'E'],
                ],
                "ABCCED".to_string(),
            ),
            true
        );
    }

    #[test]
    fn example_2() {
        // Input: board = [["A","B","C","E"],["S","F","C","S"],["A","D","E","E"]], word = "SEE"
        // Output: true
        assert_eq!(
            Solution::exist(
                vec![
                    vec!['A', 'B', 'C', 'E'],
                    vec!['S', 'F', 'C', 'S'],
                    vec!['A', 'D', 'E', 'E'],
                ],
                "SEE".to_string(),
            ),
            true
        );
    }

    #[test]
    fn example_3() {
        // Input: board = [["A","B","C","E"],["S","F","C","S"],["A","D","E","E"]], word = "ABCB"
        // Output: false
        assert_eq!(
            Solution::exist(
                vec![
                    vec!['A', 'B', 'C', 'E'],
                    vec!['S', 'F', 'C', 'S'],
                    vec!['A', 'D', 'E', 'E'],
                ],
                "ABCB".to_string(),
            ),
            false
        );
    }
}
