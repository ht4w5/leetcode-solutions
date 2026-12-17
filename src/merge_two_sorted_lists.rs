//! 21. Merge Two Sorted Lists
//! <https://leetcode.com/problems/merge-two-sorted-lists/>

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
    pub fn merge_two_lists(
        mut list1: Option<Box<ListNode>>,
        mut list2: Option<Box<ListNode>>,
    ) -> Option<Box<ListNode>> {
        fn append<'a>(
            tail: &'a mut Option<Box<ListNode>>,
            list: &mut Option<Box<ListNode>>,
        ) -> &'a mut Option<Box<ListNode>> {
            let mut node = list.take().unwrap();
            *list = node.next.take();
            &mut tail.insert(node).next
        }

        let mut head = None;
        let mut tail = &mut head;

        while let (Some(n1), Some(n2)) = (list1.as_ref(), list2.as_ref()) {
            if n1.val < n2.val {
                tail = append(tail, &mut list1);
            } else {
                tail = append(tail, &mut list2);
            }
        }

        let rest = if list1.is_some() {
            &mut list1
        } else {
            &mut list2
        };
        while rest.is_some() {
            tail = append(tail, rest);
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
        // Input: list1 = [1,2,4], list2 = [1,3,4]
        // Output: [1,1,2,3,4,4]
        assert_eq!(
            to_vec(Solution::merge_two_lists(
                from_vec(&[1, 2, 4]),
                from_vec(&[1, 3, 4])
            )),
            vec![1, 1, 2, 3, 4, 4]
        );
    }

    #[test]
    fn example_2() {
        // Input: list1 = [], list2 = []
        // Output: []
        assert_eq!(
            to_vec(Solution::merge_two_lists(from_vec(&[]), from_vec(&[]))),
            Vec::<i32>::new()
        );
    }

    #[test]
    fn example_3() {
        // Input: list1 = [], list2 = [0]
        // Output: [0]
        assert_eq!(
            to_vec(Solution::merge_two_lists(from_vec(&[]), from_vec(&[0]))),
            vec![0]
        );
    }
}
