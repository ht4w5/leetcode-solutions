//! 207. Course Schedule
//! <https://leetcode.com/problems/course-schedule/>

struct Solution;

impl Solution {
    pub fn can_finish(num_courses: i32, prerequisites: Vec<Vec<i32>>) -> bool {
        todo!()
    }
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
        assert_eq!(
            Solution::can_finish(2, vec![vec![1, 0], vec![0, 1]]),
            false
        );
    }
}
