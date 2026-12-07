//! 438. Find All Anagrams in a String
//! <https://leetcode.com/problems/find-all-anagrams-in-a-string/>

struct Solution;

use std::collections::VecDeque;

impl Solution {
    pub fn find_anagrams(s: String, p: String) -> Vec<i32> {
        assert!(1 <= s.len() && 1 <= p.len());
        if s.len() < p.len() {
            return vec![];
        }

        let mut window = VecDeque::with_capacity(p.len());
        let p_fp = FingerPrint::from_str(&p);
        let mut answers = Vec::new();
        let mut window_fp = FingerPrint::new();
        let s_bytes = s.as_bytes();

        for i in 0..p.len() {
            let letter = s_bytes[i];
            window.push_back(letter);
            window_fp.insert(letter);
        }

        for i in p.len()..s.len() {
            if p_fp == window_fp {
                answers.push((i - p.len()) as i32);
            }

            let letter = s_bytes[i];
            window.push_back(letter);
            window_fp.insert(letter);
            window_fp.remove(window.pop_front().unwrap());
        }

        if p_fp == window_fp {
            answers.push((s.len() - p.len()) as i32);
        }

        answers
    }
}

#[derive(PartialEq)]
struct FingerPrint {
    counts: [usize; 26],
}

impl FingerPrint {
    fn count_index(letter: u8) -> usize {
        assert!(b'a' <= letter && letter <= b'z');
        (letter - b'a') as usize
    }

    fn new() -> Self {
        Self {
            counts: [0usize; 26],
        }
    }

    fn from_str(s: &str) -> Self {
        let mut fp = Self {
            counts: [0usize; 26],
        };
        for c in s.bytes() {
            fp.counts[Self::count_index(c)] += 1;
        }
        fp
    }

    fn insert(&mut self, letter: u8) {
        self.counts[Self::count_index(letter)] += 1;
    }

    fn remove(&mut self, letter: u8) {
        assert!(self.counts[Self::count_index(letter)] >= 1);
        self.counts[Self::count_index(letter)] -= 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: s = "cbaebabacd", p = "abc"
        // Output: [0,6]
        // any order accepted
        let mut result = Solution::find_anagrams("cbaebabacd".to_string(), "abc".to_string());
        result.sort();
        assert_eq!(result, vec![0, 6]);
    }

    #[test]
    fn example_2() {
        // Input: s = "abab", p = "ab"
        // Output: [0,1,2]
        // any order accepted
        let mut result = Solution::find_anagrams("abab".to_string(), "ab".to_string());
        result.sort();
        assert_eq!(result, vec![0, 1, 2]);
    }
}
