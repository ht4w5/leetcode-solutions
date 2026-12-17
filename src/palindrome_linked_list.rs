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
        let mut len = 0usize;
        let mut ptr = head.as_ref();
        while let Some(n) = ptr {
            len += 1;
            ptr = n.next.as_ref();
        }

        let mut rest = head;
        let mut rev: Option<Box<ListNode>> = None;
        for _ in 0..len / 2 {
            let mut node = rest.unwrap();
            rest = node.next;
            node.next = rev;
            rev = Some(node);
        }

        let mut former = rev.as_ref();
        let mut latter = rest.as_ref();
        if len % 2 != 0 {
            latter = latter.unwrap().next.as_ref();
        }

        for _ in 0..len / 2 {
            let f = former.unwrap();
            let l = latter.unwrap();
            if f.val != l.val {
                return false;
            }
            former = f.next.as_ref();
            latter = l.next.as_ref();
        }

        true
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
    fn odd_length() {
        // Middle element is skipped.
        assert_eq!(Solution::is_palindrome(from_vec(&[1, 2, 3, 2, 1])), true);
        assert_eq!(Solution::is_palindrome(from_vec(&[1, 2, 3, 4, 1])), false);
    }

    #[test]
    fn single_node() {
        assert_eq!(Solution::is_palindrome(from_vec(&[7])), true);
    }

    #[test]
    fn example_2() {
        // Input: head = [1,2]
        // Output: false
        assert_eq!(Solution::is_palindrome(from_vec(&[1, 2])), false);
    }
}
