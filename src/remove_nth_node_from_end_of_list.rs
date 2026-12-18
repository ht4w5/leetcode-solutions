//! 19. Remove Nth Node From End of List
//! <https://leetcode.com/problems/remove-nth-node-from-end-of-list/>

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
    pub fn remove_nth_from_end(head: Option<Box<ListNode>>, n: i32) -> Option<Box<ListNode>> {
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
        // Input: head = [1,2,3,4,5], n = 2
        // Output: [1,2,3,5]
        assert_eq!(
            to_vec(Solution::remove_nth_from_end(
                from_vec(&[1, 2, 3, 4, 5]),
                2
            )),
            vec![1, 2, 3, 5]
        );
    }

    #[test]
    fn example_2() {
        // Input: head = [1], n = 1
        // Output: []
        assert_eq!(
            to_vec(Solution::remove_nth_from_end(from_vec(&[1]), 1)),
            Vec::<i32>::new()
        );
    }

    #[test]
    fn example_3() {
        // Input: head = [1,2], n = 1
        // Output: [1]
        assert_eq!(
            to_vec(Solution::remove_nth_from_end(from_vec(&[1, 2]), 1)),
            vec![1]
        );
    }
}
