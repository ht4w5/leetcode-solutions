//! 207. Course Schedule
//! <https://leetcode.com/problems/course-schedule/>

struct Solution;

use std::collections::HashMap;

impl Solution {
    pub fn can_finish(num_courses: i32, prerequisites: Vec<Vec<i32>>) -> bool {
        let mut edges: HashMap<i32, Vec<i32>> = HashMap::new();

        for e in prerequisites.iter() {
            edges.entry(e[0]).or_insert(Vec::new()).push(e[1]);
        }

        let edges = edges;
        let mut state: Vec<State> = vec![State::Unseen; num_courses as usize];

        fn dfs(x: i32, edges: &HashMap<i32, Vec<i32>>, state: &mut [State]) -> bool {
            state[x as usize] = State::Seen;
            if let Some(pqs) = edges.get(&x) {
                for p in pqs.iter() {
                    match state[*p as usize] {
                        State::Unseen => {
                            if dfs(*p, edges, state) {
                                return true;
                            }
                        }
                        State::Seen => {
                            return true;
                        }
                        State::Resolved => {
                            continue;
                        }
                    }
                }
            }
            state[x as usize] = State::Resolved;
            false
        }

        for i in 0..num_courses {
            if state[i as usize] == State::Unseen && dfs(i, &edges, &mut state) {
                return false;
            }
        }

        true
    }
}

#[derive(PartialEq, Eq, Clone, Copy)]
enum State {
    Unseen,
    Seen,
    Resolved,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: numCourses = 2, prerequisites = [[1,0]]
        // Output: true
        assert_eq!(Solution::can_finish(2, vec![vec![1, 0]]), true);
    }

    #[test]
    fn example_2() {
        // Input: numCourses = 2, prerequisites = [[1,0],[0,1]]
        // Output: false
        assert_eq!(Solution::can_finish(2, vec![vec![1, 0], vec![0, 1]]), false);
    }
}
