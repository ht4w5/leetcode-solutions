//! 39. Combination Sum
//! <https://leetcode.com/problems/combination-sum/>

struct Solution;

impl Solution {
    pub fn combination_sum(candidates: Vec<i32>, target: i32) -> Vec<Vec<i32>> {
        let mut cdd_desc = candidates;
        cdd_desc.sort_unstable_by(|a, b| b.cmp(a));

        fn bt(
            mut idx: usize,
            chosen: &mut Vec<i32>,
            cdd_desc: &Vec<i32>,
            sum: i32,
            target: i32,
            res: &mut Vec<Vec<i32>>,
        ) {
            match sum.cmp(&target) {
                std::cmp::Ordering::Equal => {
                    res.push(chosen.to_owned());
                    return;
                }
                std::cmp::Ordering::Greater => {
                    unreachable!();
                }
                std::cmp::Ordering::Less => {
                    let delta = target - sum;
                    while idx < cdd_desc.len() && cdd_desc[idx] > delta {
                        idx += 1;
                    }
                    if idx >= cdd_desc.len() {
                        return;
                    }
                    for i in idx..cdd_desc.len() {
                        chosen.push(cdd_desc[i]);
                        bt(i, chosen, cdd_desc, sum + cdd_desc[i], target, res);
                        chosen.pop();
                    }
                }
            }
        }

        let mut res = Vec::new();
        let mut chosen = Vec::new();

        bt(0, &mut chosen, &cdd_desc, 0, target, &mut res);

        res.into_iter().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sorted(mut v: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        v.iter_mut().for_each(|c| c.sort());
        v.sort();
        v
    }

    #[test]
    fn example_1() {
        // Input: candidates = [2,3,6,7], target = 7
        // Output: [[2,2,3],[7]]
        // any order accepted
        assert_eq!(
            sorted(Solution::combination_sum(vec![2, 3, 6, 7], 7)),
            sorted(vec![vec![2, 2, 3], vec![7]])
        );
    }

    #[test]
    fn example_2() {
        // Input: candidates = [2,3,5], target = 8
        // Output: [[2,2,2,2],[2,3,3],[3,5]]
        // any order accepted
        assert_eq!(
            sorted(Solution::combination_sum(vec![2, 3, 5], 8)),
            sorted(vec![vec![2, 2, 2, 2], vec![2, 3, 3], vec![3, 5],])
        );
    }

    #[test]
    fn example_3() {
        // Input: candidates = [2], target = 1
        // Output: []
        assert_eq!(
            sorted(Solution::combination_sum(vec![2], 1)),
            sorted(vec![])
        );
    }
}
