//! 200. Number of Islands
//! <https://leetcode.com/problems/number-of-islands/>

struct Solution;

impl Solution {
    pub fn num_islands(grid: Vec<Vec<char>>) -> i32 {
        todo!()
    }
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
