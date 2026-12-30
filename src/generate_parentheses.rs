//! 22. Generate Parentheses
//! <https://leetcode.com/problems/generate-parentheses/>

struct Solution;

impl Solution {
    pub fn generate_parenthesis(n: i32) -> Vec<String> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sorted(mut v: Vec<String>) -> Vec<String> {
        v.sort();
        v
    }

    #[test]
    fn example_1() {
        // Input: n = 3
        // Output: ["((()))","(()())","(())()","()(())","()()()"]
        // any order accepted
        assert_eq!(
            sorted(Solution::generate_parenthesis(3)),
            sorted(
                vec!["((()))", "(()())", "(())()", "()(())", "()()()"]
                    .into_iter()
                    .map(String::from)
                    .collect()
            )
        );
    }

    #[test]
    fn example_2() {
        // Input: n = 1
        // Output: ["()"]
        assert_eq!(
            sorted(Solution::generate_parenthesis(1)),
            sorted(vec!["()".to_string()])
        );
    }
}
