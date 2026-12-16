//! 234. Palindrome Linked List
//! <https://leetcode.com/problems/palindrome-linked-list/>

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
    pub fn is_palindrome(head: Option<Box<ListNode>>) -> bool {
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

    #[test]
    fn example_1() {
        // Input: head = [1,2,2,1]
        // Output: true
        assert_eq!(Solution::is_palindrome(from_vec(&[1, 2, 2, 1])), true);
    }

    #[test]
    fn example_2() {
        // Input: head = [1,2]
        // Output: false
        assert_eq!(Solution::is_palindrome(from_vec(&[1, 2])), false);
    }
}
