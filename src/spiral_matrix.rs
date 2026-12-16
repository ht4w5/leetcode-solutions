//! 54. Spiral Matrix
//! <https://leetcode.com/problems/spiral-matrix/>

struct Solution;

impl Solution {
    pub fn spiral_order(matrix: Vec<Vec<i32>>) -> Vec<i32> {
        let m = matrix.len();
        assert!(1 <= m);
        let n = matrix[0].len();
        assert!(1 <= n);

        let mut result = Vec::with_capacity(m * n);
        let mut state = State::Right(m as isize, n as isize);
        let mut x = 0isize;
        let mut y = 0isize;
        loop {
            match state {
                State::Right(h, w) => {
                    if w == 0 {
                        break;
                    }
                    for _ in 0..w {
                        result.push(matrix[x as usize][y as usize]);
                        y += 1;
                    }
                    y -= 1;
                    x += 1;
                    state = State::Down(h - 1, w);
                }
                State::Down(h, w) => {
                    if h == 0 {
                        break;
                    }
                    for _ in 0..h {
                        result.push(matrix[x as usize][y as usize]);
                        x += 1;
                    }
                    x -= 1;
                    y -= 1;
                    state = State::Left(h, w - 1);
                }
                State::Left(h, w) => {
                    if w == 0 {
                        break;
                    }
                    for _ in 0..w {
                        result.push(matrix[x as usize][y as usize]);
                        y -= 1;
                    }
                    y += 1;
                    x -= 1;
                    state = State::Up(h - 1, w);
                }
                State::Up(h, w) => {
                    if h == 0 {
                        break;
                    }
                    for _ in 0..h {
                        result.push(matrix[x as usize][y as usize]);
                        x -= 1;
                    }
                    x += 1;
                    y += 1;
                    state = State::Right(h, w - 1);
                }
            }
        }

        result
    }
}

// Height, width.
#[derive(PartialEq, Eq)]
enum State {
    Up(isize, isize),
    Down(isize, isize),
    Left(isize, isize),
    Right(isize, isize),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: matrix = [[1,2,3],[4,5,6],[7,8,9]]
        // Output: [1,2,3,6,9,8,7,4,5]
        assert_eq!(
            Solution::spiral_order(vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]]),
            vec![1, 2, 3, 6, 9, 8, 7, 4, 5]
        );
    }

    #[test]
    fn example_2() {
        // Input: matrix = [[1,2,3,4],[5,6,7,8],[9,10,11,12]]
        // Output: [1,2,3,4,8,12,11,10,9,5,6,7]
        assert_eq!(
            Solution::spiral_order(vec![
                vec![1, 2, 3, 4],
                vec![5, 6, 7, 8],
                vec![9, 10, 11, 12]
            ]),
            vec![1, 2, 3, 4, 8, 12, 11, 10, 9, 5, 6, 7]
        );
    }
}
