//! 15. 3Sum
//! <https://leetcode.cn/problems/3sum/>

struct Solution;

impl Solution {
    pub fn three_sum(nums: Vec<i32>) -> Vec<Vec<i32>> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: nums = [-1,0,1,2,-1,-4]
        // Output: [[-1,-1,2],[-1,0,1]]
        // any order accepted
        let mut answer = Solution::three_sum(vec![-1, 0, 1, 2, -1, -4]);
        for triplet in &mut answer {
            triplet.sort();
        }
        answer.sort();
        let mut expected = vec![vec![-1, -1, 2], vec![-1, 0, 1]];
        for triplet in &mut expected {
            triplet.sort();
        }
        expected.sort();
        assert_eq!(answer, expected);
    }

    #[test]
    fn example_2() {
        // Input: nums = [0,1,1]
        // Output: []
        assert_eq!(Solution::three_sum(vec![0, 1, 1]), Vec::<Vec<i32>>::new());
    }

    #[test]
    fn example_3() {
        // Input: nums = [0,0,0]
        // Output: [[0,0,0]]
        assert_eq!(Solution::three_sum(vec![0, 0, 0]), vec![vec![0, 0, 0]]);
    }
}
