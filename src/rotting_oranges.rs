//! 994. Rotting Oranges
//! <https://leetcode.com/problems/rotting-oranges/>

struct Solution;

use std::collections::VecDeque;

impl Solution {
    pub fn oranges_rotting(mut grid: Vec<Vec<i32>>) -> i32 {
        let m = grid.len();
        let n = grid[0].len();
        let mut num_oranges = 0usize;

        let mut fringe = VecDeque::new();
        let mut ts = 0usize;

        for x in 0..m {
            for y in 0..n {
                match grid[x][y] {
                    EMPTY => {
                        continue;
                    }
                    FRESH => {
                        num_oranges += 1;
                    }
                    ROTTEN => {
                        num_oranges += 1;
                        fringe.push_back(Op::Pos((x, y)));
                    }
                    _ => {
                        unreachable!();
                    }
                }
            }
        }

        fringe.push_back(Op::Sep);

        while let Some(op) = fringe.pop_front() {
            match op {
                Op::Pos((x, y)) => {
                    assert!(x < m && y < n);
                    num_oranges -= 1;

                    if x != 0 {
                        let x = x - 1;
                        if grid[x][y] == FRESH {
                            grid[x][y] = ROTTEN;
                            fringe.push_back(Op::Pos((x, y)));
                        }
                    }

                    if y != 0 {
                        let y = y - 1;
                        if grid[x][y] == FRESH {
                            grid[x][y] = ROTTEN;
                            fringe.push_back(Op::Pos((x, y)));
                        }
                    }

                    if x != m - 1 {
                        let x = x + 1;
                        if grid[x][y] == FRESH {
                            grid[x][y] = ROTTEN;
                            fringe.push_back(Op::Pos((x, y)));
                        }
                    }

                    if y != n - 1 {
                        let y = y + 1;
                        if grid[x][y] == FRESH {
                            grid[x][y] = ROTTEN;
                            fringe.push_back(Op::Pos((x, y)));
                        }
                    }
                }
                Op::Sep => {
                    if fringe.is_empty() {
                        break;
                    }
                    ts += 1;
                    fringe.push_back(Op::Sep);
                }
            }
        }

        if num_oranges > 0 { -1 } else { ts as i32 }
    }
}

enum Op {
    Pos((usize, usize)),
    Sep,
}

const EMPTY: i32 = 0;
const FRESH: i32 = 1;
const ROTTEN: i32 = 2;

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

    #[test]
    fn example_4() {
        assert_eq!(Solution::oranges_rotting(vec![vec![0, 2, 2]]), 0);
    }
}
