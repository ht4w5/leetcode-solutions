//! 17. Letter Combinations of a Phone Number
//! <https://leetcode.com/problems/letter-combinations-of-a-phone-number/>

struct Solution;

impl Solution {
    pub fn letter_combinations(digits: String) -> Vec<String> {
        let digits = digits.into_bytes();
        let mut res = Vec::new();
        let mut bytes = Vec::new();

        fn bt(idx: usize, digits: &Vec<u8>, bytes: &mut Vec<u8>, res: &mut Vec<String>) {
            let n = digits.len();
            if idx == n {
                res.push(String::from_utf8_lossy_owned(bytes.to_owned()));
                return;
            }

            let letters = digit_to_letters(digits[idx]);
            for l in letters.iter().copied() {
                bytes.push(l);
                bt(idx + 1, digits, bytes, res);
                bytes.pop();
            }
        }

        bt(0, &digits, &mut bytes, &mut res);

        res
    }
}

fn digit_to_letters(d: u8) -> &'static [u8] {
    match d {
        b'2' => &[b'a', b'b', b'c'],
        b'3' => &[b'd', b'e', b'f'],
        b'4' => &[b'g', b'h', b'i'],
        b'5' => &[b'j', b'k', b'l'],
        b'6' => &[b'm', b'n', b'o'],
        b'7' => &[b'p', b'q', b'r', b's'],
        b'8' => &[b't', b'u', b'v'],
        b'9' => &[b'w', b'x', b'y', b'z'],
        _ => {
            unreachable!("not a digit");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: digits = "23"
        // Output: ["ad","ae","af","bd","be","bf","cd","ce","cf"]
        // any order accepted
        let mut actual = Solution::letter_combinations("23".to_string());
        actual.sort();
        let mut expected = vec!["ad", "ae", "af", "bd", "be", "bf", "cd", "ce", "cf"]
            .into_iter()
            .map(String::from)
            .collect::<Vec<_>>();
        expected.sort();
        assert_eq!(actual, expected);
    }

    #[test]
    fn example_2() {
        // Input: digits = "2"
        // Output: ["a","b","c"]
        // any order accepted
        let mut actual = Solution::letter_combinations("2".to_string());
        actual.sort();
        let mut expected = vec!["a", "b", "c"]
            .into_iter()
            .map(String::from)
            .collect::<Vec<_>>();
        expected.sort();
        assert_eq!(actual, expected);
    }
}
