//! 206. Reverse Linked List
//! <https://leetcode.com/problems/reverse-linked-list/>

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
    pub fn reverse_list(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        fn reverse(head: Option<Box<ListNode>>, pfx: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
            if let Some(mut this) = head {
                let next = this.next.take();   
                this.next = pfx;
                reverse(next, Some(this))
            } else {
                pfx
            }
        }
        reverse(head, None)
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
        // Input: head = [1,2,3,4,5]
        // Output: [5,4,3,2,1]
        assert_eq!(
            to_vec(Solution::reverse_list(from_vec(&[1, 2, 3, 4, 5]))),
            vec![5, 4, 3, 2, 1]
        );
    }

    #[test]
    fn example_2() {
        // Input: head = [1,2]
        // Output: [2,1]
        assert_eq!(
            to_vec(Solution::reverse_list(from_vec(&[1, 2]))),
            vec![2, 1]
        );
    }

    #[test]
    fn example_3() {
        // Input: head = []
        // Output: []
        assert_eq!(to_vec(Solution::reverse_list(from_vec(&[]))), vec![]);
    }
}
