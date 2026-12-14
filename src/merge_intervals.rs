//! 56. Merge Intervals
//! <https://leetcode.com/problems/merge-intervals/>

use std::collections::{BTreeMap, btree_map::Entry};

struct Solution;

impl Solution {
    pub fn merge(intervals: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let mut edges: BTreeMap<i32, Direction> = BTreeMap::new();

        for iv in intervals.iter() {
            match edges.entry(iv[0]) {
                Entry::Occupied(o) => {
                    if 
                },
                Entry::Vacant(o) => {

                }
            }
            
        }

        let mut stack: Vec<Edge> = Vec::new();
        let mut state = State::BetweenIntervals;
        let mut it = edges.into_iter();
        let mut merged: Vec<Vec<i32>> = Vec::new();

        loop {
            match state {
                State::BetweenIntervals => {
                    if let Some(e) = it.next() {
                        assert!(stack.is_empty());
                        assert!(matches!(e.dir, Direction::Left));
                        stack.push(e);
                        state = State::InInterval;
                    } else {
                        break;
                    }
                },
                State::InInterval => {
                    if let Some(e) = it.next() {
                        match e.dir {
                            Direction::Left => {
                                stack.push(e);
                            }
                            Direction::Right => {
                                let poped = stack.pop().unwrap();
                                if stack.is_empty() {
                                    merged.push(vec![poped.value, e.value]);
                                }
                                state = State::BetweenIntervals;
                            }
                        }
                    } else {
                        unreachable!();
                    }
                }
            }
        }

        merged
    }
}

enum State {
    InInterval,
    BetweenIntervals,
}

enum Direction {
    Left,
    Right,
}

struct Edge {
    value: i32,
    dir: Direction,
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
}
