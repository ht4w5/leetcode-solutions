//! 2. Add Two Numbers
//! <https://leetcode.com/problems/add-two-numbers/>

#[derive(PartialEq, Eq, Clone, Debug)]
pub struct ListNode {
    pub val: i32,
    pub next: Option<Box<ListNode>>,
}

impl ListNode {
    #[inline]
    pub fn new(val: i32) -> Self {
        ListNode { next: None, val }
    }
}

struct Solution;

impl Solution {
    pub fn add_two_numbers(
        mut l1: Option<Box<ListNode>>,
        mut l2: Option<Box<ListNode>>,
    ) -> Option<Box<ListNode>> {
        let mut head = None;
        let mut tail = &mut head;

        let mut carry = 0i32;
        loop {
            let mut l1_end = false;
            let mut l2_end = false;
            let n1_val = match l1 {
                Some(n1) => {
                    l1 = n1.next;
                    n1.val
                }
                None => {
                    l1_end = true;
                    0
                }
            };

            let n2_val = match l2 {
                Some(n2) => {
                    l2 = n2.next;
                    n2.val
                }
                None => {
                    l2_end = true;
                    0
                }
            };

            if l1_end && l2_end && carry == 0 {
                break;
            }

            let mut val = n1_val + n2_val + carry;
            if val >= 10 {
                val -= 10;
                carry = 1;
            } else {
                carry = 0;
            }

            tail = &mut tail.insert(Box::new(ListNode { val, next: None })).next;
        }

        head
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn from_vec(vals: &[i32]) -> Option<Box<ListNode>> {
        let mut head = None;
        for &v in vals.iter().rev() {
            let mut node = Box::new(ListNode::new(v));
            node.next = head;
            head = Some(node);
        }
        head
    }

    fn to_vec(mut list: Option<Box<ListNode>>) -> Vec<i32> {
        let mut out = Vec::new();
        while let Some(node) = list {
            out.push(node.val);
            list = node.next;
        }
        out
    }

    #[test]
    fn example_1() {
        // Input: l1 = [2,4,3], l2 = [5,6,4]
        // Output: [7,0,8]
        assert_eq!(
            to_vec(Solution::add_two_numbers(
                from_vec(&[2, 4, 3]),
                from_vec(&[5, 6, 4])
            )),
            vec![7, 0, 8]
        );
    }

    #[test]
    fn example_2() {
        // Input: l1 = [0], l2 = [0]
        // Output: [0]
        assert_eq!(
            to_vec(Solution::add_two_numbers(from_vec(&[0]), from_vec(&[0]))),
            vec![0]
        );
    }

    #[test]
    fn example_3() {
        // Input: l1 = [9,9,9,9,9,9,9], l2 = [9,9,9,9]
        // Output: [8,9,9,9,0,0,0,1]
        assert_eq!(
            to_vec(Solution::add_two_numbers(
                from_vec(&[9, 9, 9, 9, 9, 9, 9]),
                from_vec(&[9, 9, 9, 9])
            )),
            vec![8, 9, 9, 9, 0, 0, 0, 1]
        );
    }

    #[test]
    fn example_4() {
        assert_eq!(
            to_vec(Solution::add_two_numbers(
                from_vec(&[2, 4, 9]),
                from_vec(&[5, 6, 4, 9])
            )),
            vec![7, 0, 4, 0, 1]
        );
    }

    #[test]
    fn example_5() {
        assert_eq!(
            to_vec(Solution::add_two_numbers(
                from_vec(&[9]),
                from_vec(&[1, 9, 9, 9, 9, 9, 9, 9, 9, 9])
            )),
            vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]
        );
    }
}
