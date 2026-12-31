//! 131. Palindrome Partitioning
//! <https://leetcode.com/problems/palindrome-partitioning/>

struct Solution;

impl Solution {
    pub fn partition(s: String) -> Vec<Vec<String>> {
        fn bt<'a>(
            i: usize,
            is_pal: &Vec<Vec<bool>>,
            bytes: &'a [u8],
            ans: &mut Vec<&'a [u8]>,
            ret: &mut Vec<Vec<String>>,
        ) {
            if i == bytes.len() {
                ret.push(
                    ans.iter()
                        .map(|e| String::from_utf8_lossy(*e).into_owned())
                        .collect(),
                );
                return;
            }

            for j in i..bytes.len() {
                if is_pal[i][j] {
                    ans.push(&bytes[i..=j]);
                    bt(j + 1, is_pal, bytes, ans, ret);
                    ans.pop();
                }
            }
        }

        let is_pal = find_pal_dp(&s);
        let bytes = s.as_bytes();
        let mut ans = Vec::with_capacity(bytes.len());
        let mut ret = Vec::new();
        bt(0, &is_pal, bytes, &mut ans, &mut ret);
        ret
    }
}

fn find_pal_dp(s: &String) -> Vec<Vec<bool>> {
    let mut is_pal = vec![vec![false; s.len()]; s.len()];
    let bytes = s.as_bytes();

    for i in 0..s.len() {
        is_pal[i][i] = true;
    }

    for i in 0..s.len() - 1 {
        if bytes[i] == bytes[i + 1] {
            is_pal[i][i + 1] = true;
        }
    }

    if s.len() >= 3 {
        for l in 3..=s.len() {
            for i in 0..=s.len() - l {
                let j = i + l - 1;
                if bytes[i] == bytes[j] && is_pal[i + 1][j - 1] {
                    is_pal[i][j] = true;
                }
            }
        }
    }
    is_pal
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sorted(mut v: Vec<Vec<String>>) -> Vec<Vec<String>> {
        v.sort();
        v
    }

    #[test]
    fn example_1() {
        // Input: s = "aab"
        // Output: [["a","a","b"],["aa","b"]]
        // any order accepted
        assert_eq!(
            sorted(Solution::partition("aab".to_string())),
            sorted(vec![
                vec!["a".to_string(), "a".to_string(), "b".to_string()],
                vec!["aa".to_string(), "b".to_string()],
            ])
        );
    }

    #[test]
    fn example_2() {
        // Input: s = "a"
        // Output: [["a"]]
        assert_eq!(
            sorted(Solution::partition("a".to_string())),
            sorted(vec![vec!["a".to_string()]])
        );
    }

    #[test]
    fn test_find_pal_dp_len_1() {
        assert_eq!(find_pal_dp(&String::from("a")), vec![vec![true]]);
    }

    #[test]
    fn test_find_pal_dp_len_2() {
        assert_eq!(
            find_pal_dp(&String::from("aa")),
            vec![vec![true, true], vec![false, true]]
        );
        assert_eq!(
            find_pal_dp(&String::from("ab")),
            vec![vec![true, false], vec![false, true]]
        );
    }

    #[test]
    fn test_find_pal_dp_len_3() {
        assert_eq!(
            find_pal_dp(&String::from("aaa")),
            vec![
                vec![true, true, true],
                vec![false, true, true],
                vec![false, false, true]
            ]
        );
        assert_eq!(
            find_pal_dp(&String::from("aba")),
            vec![
                vec![true, false, true],
                vec![false, true, false],
                vec![false, false, true]
            ]
        );
        assert_eq!(
            find_pal_dp(&String::from("abc")),
            vec![
                vec![true, false, false],
                vec![false, true, false],
                vec![false, false, true]
            ]
        );
        assert_eq!(
            find_pal_dp(&String::from("aac")),
            vec![
                vec![true, true, false],
                vec![false, true, false],
                vec![false, false, true]
            ]
        );
        assert_eq!(
            find_pal_dp(&String::from("acc")),
            vec![
                vec![true, false, false],
                vec![false, true, true],
                vec![false, false, true]
            ]
        );
    }
}
