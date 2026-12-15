//! 56. Merge Intervals
//! <https://leetcode.com/problems/merge-intervals/>

struct Solution;

impl Solution {
    pub fn merge(intervals: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let mut intervals = intervals;

        intervals.sort_unstable_by_key(|e| e[0]);

        let mut merged: Vec<Vec<i32>> = Vec::new();
        let mut it = intervals.into_iter();

        merged.push(it.next().unwrap());

        while let Some(e) = it.next() {
            let last = merged.last_mut().unwrap();

            if e[1] < last[1] {
                continue;
            } else if e[0] > last[1] {
                merged.push(e);
            } else {
                *last = vec![last[0], e[1]];
            }
        }

        merged
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: intervals = [[1,3],[2,6],[8,10],[15,18]]
        // Output: [[1,6],[8,10],[15,18]]
        assert_eq!(
            Solution::merge(vec![vec![1, 3], vec![2, 6], vec![8, 10], vec![15, 18]]),
            vec![vec![1, 6], vec![8, 10], vec![15, 18]]
        );
    }

    #[test]
    fn example_2() {
        // Input: intervals = [[1,4],[4,5]]
        // Output: [[1,5]]
        assert_eq!(
            Solution::merge(vec![vec![1, 4], vec![4, 5]]),
            vec![vec![1, 5]]
        );
    }

    #[test]
    fn example_3() {
        // Input: intervals = [[4,7],[1,4]]
        // Output: [[1,7]]
        assert_eq!(
            Solution::merge(vec![vec![4, 7], vec![1, 4]]),
            vec![vec![1, 7]]
        );
    }

    #[test]
    fn example_4() {
        assert_eq!(
            Solution::merge(vec![vec![1, 4], vec![1, 5]]),
            vec![vec![1, 5]]
        );
    }
}
