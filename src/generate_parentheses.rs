//! 22. Generate Parentheses
//! <https://leetcode.com/problems/generate-parentheses/>

struct Solution;

impl Solution {
    pub fn generate_parenthesis(n: i32) -> Vec<String> {
        fn bt(
            num_pairs: usize,
            num_lefts: usize,
            num_rights: usize,
            bytes: &mut Vec<u8>,
            ans: &mut Vec<String>,
        ) {
            if bytes.len() == num_pairs * 2 {
                ans.push(String::from_utf8_lossy_owned(bytes.to_owned()));
                return;
            }

            if num_lefts < num_pairs {
                bytes.push(b'(');
                bt(num_pairs, num_lefts + 1, num_rights, bytes, ans);
                bytes.pop();
            }

            if num_rights < num_lefts {
                bytes.push(b')');
                bt(num_pairs, num_lefts, num_rights + 1, bytes, ans);
                bytes.pop();
            }
        }

        let mut bytes = Vec::with_capacity(n as usize * 2);
        let mut ans = Vec::new();

        bt(n as usize, 0, 0, &mut bytes, &mut ans);
        ans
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
