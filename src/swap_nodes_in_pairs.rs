//! 24. Swap Nodes in Pairs
//! <https://leetcode.com/problems/swap-nodes-in-pairs/>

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
    pub fn swap_pairs(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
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
        // Input: head = [1,2,3,4]
        // Output: [2,1,4,3]
        assert_eq!(
            to_vec(Solution::swap_pairs(from_vec(&[1, 2, 3, 4]))),
            vec![2, 1, 4, 3]
        );
    }

    #[test]
    fn example_2() {
        // Input: head = []
        // Output: []
        assert_eq!(
            to_vec(Solution::swap_pairs(from_vec(&[]))),
            Vec::<i32>::new()
        );
    }

    #[test]
    fn example_3() {
        // Input: head = [1]
        // Output: [1]
        assert_eq!(to_vec(Solution::swap_pairs(from_vec(&[1]))), vec![1]);
    }

    #[test]
    fn example_4() {
        // Input: head = [1,2,3]
        // Output: [2,1,3]
        assert_eq!(
            to_vec(Solution::swap_pairs(from_vec(&[1, 2, 3]))),
            vec![2, 1, 3]
        );
    }
}
