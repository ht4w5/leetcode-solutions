//! 3. Longest Substring Without Repeating Characters
//! <https://leetcode.com/problems/longest-substring-without-repeating-characters/>

struct Solution;

use std::collections::{HashSet, VecDeque};

impl Solution {
    pub fn length_of_longest_substring(s: String) -> i32 {
        let mut char_set: HashSet<u8> = HashSet::new();
        let mut window: VecDeque<u8> = VecDeque::new();

        let mut max_len = 0usize;
        let mut state = State::Grow;
        let mut it = s.bytes();
        let mut dupe_char = 0u8;
        loop {
            match state {
                State::Grow => {
                    if let Some(c) = it.next() {
                        window.push_back(c);
                        if !char_set.insert(c) {
                            dupe_char = c;
                            state = State::Shrink;
                            max_len = max_len.max(window.len() - 1);
                        }
                    } else {
                        max_len = max_len.max(window.len());
                        break;
                    }
                }
                State::Shrink => loop {
                    if let Some(evicted) = window.pop_front() {
                        if evicted == dupe_char {
                            state = State::Grow;
                            break;
                        } else {
                            char_set.remove(&evicted);
                        }
                    } else {
                        state = State::Grow;
                        break;
                    }
                },
            }
        }

        max_len as i32
    }
}

enum State {
    Grow,
    Shrink,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: s = "abcabcbb"
        // Output: 3
        assert_eq!(
            Solution::length_of_longest_substring("abcabcbb".to_string()),
            3
        );
    }

    #[test]
    fn example_2() {
        // Input: s = "bbbbb"
        // Output: 1
        assert_eq!(
            Solution::length_of_longest_substring("bbbbb".to_string()),
            1
        );
    }

    #[test]
    fn example_3() {
        // Input: s = "pwwkew"
        // Output: 3
        assert_eq!(
            Solution::length_of_longest_substring("pwwkew".to_string()),
            3
        );
    }
}
