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
        l1: Option<Box<ListNode>>,
        l2: Option<Box<ListNode>>,
    ) -> Option<Box<ListNode>> {
        todo!()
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
            to_vec(Solution::add_two_numbers(from_vec(&[2, 4, 3]), from_vec(&[5, 6, 4]))),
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
}
