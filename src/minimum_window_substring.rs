//! 76. Minimum Window Substring
//! <https://leetcode.com/problems/minimum-window-substring/>

use std::collections::{HashSet, VecDeque};

struct Solution;

impl Solution {
    pub fn min_window(s: String, t: String) -> String {
        // Pre-process s.
        let s = s.into_bytes();

        let mut t_charset: HashSet<u8> = HashSet::new();
        for ch in t.bytes() {
            t_charset.insert(ch);
        }

        let mut s_start = 0usize;
        let mut s_end: usize = 0usize;
        for (i, ch) in s.iter().enumerate() {
            if t_charset.contains(ch) {
                s_start = i;
                break;
            }
        }

        for (i, ch) in s.iter().enumerate().rev() {
            if t_charset.contains(ch) {
                s_end = i + 1;
                break;
            }
        }

        eprintln!("s trimmed to s[{s_start}..{s_end}]");
        let s_trimmed = &s[s_start..s_end];

        // Fingerprint t.
        let mut tfp = WindowFingerprint::from_str(&t);
        let mut window: VecDeque<u8> = VecDeque::new();
        let mut state = State::Grow;
        let mut it = s_trimmed.iter().copied();

        let mut front = 0usize;
        let mut back = 0usize;
        let mut best_front = 0usize;
        let mut best_back = usize::MAX;
        loop {
            match state {
                State::Grow => {
                    eprintln!("growing window");
                    if let Some(ch) = it.next() {
                        back += 1;
                        window.push_back(ch);
                        tfp.decrement(ch);
                        if tfp.satisfied() {
                            eprintln!("found satisfied substring at s[{front}..{back}]");
                            state = State::Shrink;
                            continue;
                        }
                    } else {
                        eprintln!("scan end");
                        eprintln!();
                        break;
                    }
                }
                State::Shrink => {
                    eprintln!("shrinking window");
                    if let Some(ch) = window.pop_front() {
                        front += 1;
                        tfp.increment(ch);
                        if !tfp.satisfied() {
                            state = State::Grow;
                            if back - (front - 1) < best_back - best_front {
                                best_back = back;
                                best_front = front - 1;
                                eprintln!(
                                    "found local best substring at s[{best_front}..{best_back}]"
                                );
                            }
                            continue;
                        }
                    } else {
                        state = State::Grow;
                        continue;
                    }
                }
            }
        }

        if best_back == usize::MAX {
            best_back = 0;
        }

        String::from(std::str::from_utf8(&s_trimmed[best_front..best_back]).unwrap())
    }
}

enum State {
    Grow,
    Shrink,
}

struct WindowFingerprint {
    unsatisfied_cnt: usize,
    lowercase: [isize; 26],
    uppercase: [isize; 26],
}

impl WindowFingerprint {
    fn new() -> Self {
        Self {
            unsatisfied_cnt: 0,
            lowercase: [0isize; 26],
            uppercase: [0isize; 26],
        }
    }

    fn from_str(s: &str) -> Self {
        let mut wfp = Self::new();
        for ch in s.bytes() {
            wfp.increment(ch);
        }
        wfp
    }

    fn satisfied(&self) -> bool {
        self.unsatisfied_cnt == 0
    }

    fn increment(&mut self, ch: u8) {
        if ch.is_ascii_lowercase() {
            let idx = (ch - b'a') as usize;
            self.lowercase[idx] += 1;
            if self.lowercase[idx] == 1 {
                self.unsatisfied_cnt += 1;
            }
        } else {
            let idx = (ch - b'A') as usize;
            self.uppercase[idx] += 1;
            if self.uppercase[idx] == 1 {
                self.unsatisfied_cnt += 1;
            }
        }
    }

    fn decrement(&mut self, ch: u8) {
        if ch.is_ascii_lowercase() {
            let idx = (ch - b'a') as usize;
            self.lowercase[idx] -= 1;
            if self.lowercase[idx] == 0 {
                self.unsatisfied_cnt -= 1;
            }
        } else {
            let idx = (ch - b'A') as usize;
            self.uppercase[idx] -= 1;
            if self.uppercase[idx] == 0 {
                self.unsatisfied_cnt -= 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: s = "ADOBECODEBANC", t = "ABC"
        // Output: "BANC"
        assert_eq!(
            Solution::min_window("ADOBECODEBANC".to_string(), "ABC".to_string()),
            "BANC".to_string()
        );
    }

    #[test]
    fn example_2() {
        // Input: s = "a", t = "a"
        // Output: "a"
        assert_eq!(
            Solution::min_window("a".to_string(), "a".to_string()),
            "a".to_string()
        );
    }

    #[test]
    fn example_3() {
        // Input: s = "a", t = "aa"
        // Output: ""
        assert_eq!(
            Solution::min_window("a".to_string(), "aa".to_string()),
            "".to_string()
        );
    }

    #[test]
    fn example_4() {
        assert_eq!(
            Solution::min_window("cabwefgewcwaefgcf".to_string(), "cae".to_string()),
            "cwae".to_string()
        );
    }
}
