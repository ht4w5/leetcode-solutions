//! 200. Number of Islands
//! <https://leetcode.com/problems/number-of-islands/>

struct Solution;

impl Solution {
    pub fn num_islands(mut grid: Vec<Vec<char>>) -> i32 {
        let m = grid.len();
        let n = grid[0].len();

        let mut fringe: Vec<Pos> = Vec::new();
        let mut cnt = 0usize;

        for x in 0..grid.len() {
            for y in 0..grid[0].len() {
                if grid[x][y] == '0' {
                    continue;
                }

                cnt += 1;

                fringe.clear();
                fringe.push(Pos { x, y });

                while let Some(pos) = fringe.pop() {
                    assert!(pos.x < m && pos.y < n);
                    grid[pos.x][pos.y] = '0';
                    if pos.x != 0 {
                        let x = pos.x - 1;
                        let y = pos.y;

                        if grid[x][y] == '1' {
                            fringe.push(Pos { x, y });
                        }
                    }

                    if pos.y != 0 {
                        let x = pos.x;
                        let y = pos.y - 1;

                        if grid[x][y] == '1' {
                            fringe.push(Pos { x, y });
                        }
                    }

                    if pos.x != m - 1 {
                        let x = pos.x + 1;
                        let y = pos.y;

                        if grid[x][y] == '1' {
                            fringe.push(Pos { x, y });
                        }
                    }

                    if pos.y != n - 1 {
                        let x = pos.x;
                        let y = pos.y + 1;

                        if grid[x][y] == '1' {
                            fringe.push(Pos { x, y });
                        }
                    }
                }
            }
        }

        cnt as i32
    }
}

struct Pos {
    x: usize,
    y: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: grid = [
        //   ["1","1","1","1","0"],
        //   ["1","1","0","1","0"],
        //   ["1","1","0","0","0"],
        //   ["0","0","0","0","0"]
        // ]
        // Output: 1
        assert_eq!(
            Solution::num_islands(vec![
                vec!['1', '1', '1', '1', '0'],
                vec!['1', '1', '0', '1', '0'],
                vec!['1', '1', '0', '0', '0'],
                vec!['0', '0', '0', '0', '0'],
            ]),
            1
        );
    }

    #[test]
    fn example_2() {
        // Input: grid = [
        //   ["1","1","0","0","0"],
        //   ["1","1","0","0","0"],
        //   ["0","0","1","0","0"],
        //   ["0","0","0","1","1"]
        // ]
        // Output: 3
        assert_eq!(
            Solution::num_islands(vec![
                vec!['1', '1', '0', '0', '0'],
                vec!['1', '1', '0', '0', '0'],
                vec!['0', '0', '1', '0', '0'],
                vec!['0', '0', '0', '1', '1'],
            ]),
            3
        );
    }
}
