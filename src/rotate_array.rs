//! 189. Rotate Array
//! <https://leetcode.com/problems/rotate-array/>

struct Solution;

impl Solution {
    pub fn rotate(nums: &mut Vec<i32>, k: i32) {
        let k = k as usize % nums.len();
        let steps = gcd(nums.len(), k);

        for start in 0..steps {
            let mut i = start;
            let mut buf = nums[start];
            loop {
                let next = (i + k) % nums.len();
                std::mem::swap(&mut buf, &mut nums[next]);
                if next == start {
                    break;
                }
                i = next;
            }
        }
    }
}

fn gcd(mut a:usize, mut b:usize) -> usize {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: nums = [1,2,3,4,5,6,7], k = 3
        // Output: [5,6,7,1,2,3,4]
        let mut nums = vec![1, 2, 3, 4, 5, 6, 7];
        Solution::rotate(&mut nums, 3);
        assert_eq!(nums, vec![5, 6, 7, 1, 2, 3, 4]);
    }

    #[test]
    fn example_2() {
        // Input: nums = [-1,-100,3,99], k = 2
        // Output: [3,99,-1,-100]
        let mut nums = vec![-1, -100, 3, 99];
        Solution::rotate(&mut nums, 2);
        assert_eq!(nums, vec![3, 99, -1, -100]);
    }
}
