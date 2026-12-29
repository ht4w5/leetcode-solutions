//! 46. Permutations
//! <https://leetcode.com/problems/permutations/>

struct Solution;

impl Solution {
    pub fn permute(mut nums: Vec<i32>) -> Vec<Vec<i32>> {
        fn bt(first: usize, output: &mut Vec<i32>, results: &mut Vec<Vec<i32>>) {
            let n = output.len();
            if first == n {
                results.push(output.clone());
            }

            for i in first..n {
                output.swap(first, i);
                bt(first + 1, output, results);
                output.swap(first, i);
            }
        }

        let mut results = Vec::new();
        bt(0, &mut nums, &mut results);
        results
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn normalize(mut permutations: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        permutations.sort();
        permutations
    }

    #[test]
    fn example_1() {
        // Input: nums = [1,2,3]
        // Output: [[1,2,3],[1,3,2],[2,1,3],[2,3,1],[3,1,2],[3,2,1]]
        // any order accepted
        let expected = vec![
            vec![1, 2, 3],
            vec![1, 3, 2],
            vec![2, 1, 3],
            vec![2, 3, 1],
            vec![3, 1, 2],
            vec![3, 2, 1],
        ];
        assert_eq!(
            normalize(Solution::permute(vec![1, 2, 3])),
            normalize(expected)
        );
    }

    #[test]
    fn example_2() {
        // Input: nums = [0,1]
        // Output: [[0,1],[1,0]]
        // any order accepted
        let expected = vec![vec![0, 1], vec![1, 0]];
        assert_eq!(
            normalize(Solution::permute(vec![0, 1])),
            normalize(expected)
        );
    }

    #[test]
    fn example_3() {
        // Input: nums = [1]
        // Output: [[1]]
        assert_eq!(Solution::permute(vec![1]), vec![vec![1]]);
    }
}
