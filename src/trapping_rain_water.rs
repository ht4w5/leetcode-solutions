//! 42. Trapping Rain Water
//! <https://leetcode.com/problems/trapping-rain-water/>

struct Solution;

impl Solution {
    pub fn trap(height: Vec<i32>) -> i32 {
        let n = height.len();
        assert!(1 <= n && n <= 20_000);
        if n <= 2 {
            return 0;
        }

        let mut volume = 0i32;
        let mut state = State::Init;

        let mut left = 0usize;
        let mut right: usize = 0usize;
        loop {
            match state {
                State::Init => {
                    let mut scan = 1;
                    let mut prev_height = height[0];
                    while scan < n && height[scan] >= prev_height {
                        prev_height = height[scan];
                        scan += 1;
                    }

                    if scan == n {
                        return 0;
                    }

                    left = scan - 1;
                    state = State::FindNext;
                }
                State::FindNext => {
                    if left >= n - 1 {
                        return volume;
                    }
                    let left_height = height[left];
                    let mut scan = left + 1;
                    let mut max_seen_height = 0i32;
                    while scan < n && left_height > height[scan] {
                        max_seen_height = max_seen_height.max(height[scan]);
                        scan += 1;
                    }

                    if scan == n {
                        scan = left + 1;
                        while height[scan] < max_seen_height {
                            scan += 1;
                        }

                        right = scan;
                        state = State::CalcVolume;
                        continue;
                    }

                    let mut prev_height = height[scan];
                    scan += 1;
                    while scan < n && height[scan] >= prev_height {
                        prev_height = height[scan];
                        scan += 1;
                    }

                    if scan == n {
                        right = scan - 1;
                        state = State::CalcVolume;
                        continue;
                    }

                    right = scan - 1;
                    state = State::CalcVolume;
                }
                State::CalcVolume => {
                    let water_height = height[left].min(height[right]);

                    for i in left + 1..=right {
                        let volume_delta = water_height - height[i];
                        if volume_delta <= 0 {
                            break;
                        }
                        volume += volume_delta;
                    }

                    left = right;
                    state = State::FindNext;
                }
            }
        }
    }
}

enum State {
    Init,
    FindNext,
    CalcVolume,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input: height = [0,1,0,2,1,0,1,3,2,1,2,1]
        // Output: 6
        assert_eq!(Solution::trap(vec![0, 1, 0, 2, 1, 0, 1, 3, 2, 1, 2, 1]), 6);
    }

    #[test]
    fn example_2() {
        // Input: height = [4,2,0,3,2,5]
        // Output: 9
        assert_eq!(Solution::trap(vec![4, 2, 0, 3, 2, 5]), 9);
    }

    #[test]
    fn example_3() {
        assert_eq!(Solution::trap(vec![4, 2, 3]), 1);
    }

    #[test]
    fn example_4() {
        assert_eq!(Solution::trap(vec![4, 2, 3, 2, 3]), 2);
    }
}
