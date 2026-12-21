//! 226. Invert Binary Tree
//! <https://leetcode.com/problems/invert-binary-tree/>

use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug, PartialEq, Eq)]
pub struct TreeNode {
    pub val: i32,
    pub left: Option<Rc<RefCell<TreeNode>>>,
    pub right: Option<Rc<RefCell<TreeNode>>>,
}

impl TreeNode {
    #[inline]
    pub fn new(val: i32) -> Self {
        TreeNode {
            val,
            left: None,
            right: None,
        }
    }
}

struct Solution;

impl Solution {
    pub fn invert_tree(root: Option<Rc<RefCell<TreeNode>>>) -> Option<Rc<RefCell<TreeNode>>> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    fn from_level_order(vals: &[Option<i32>]) -> Option<Rc<RefCell<TreeNode>>> {
        let first = vals.first().copied().flatten()?;
        let root = Rc::new(RefCell::new(TreeNode::new(first)));
        let mut queue = VecDeque::from([root.clone()]);
        let mut i = 1;
        while let Some(node) = queue.pop_front() {
            if i >= vals.len() {
                break;
            }
            if let Some(v) = vals[i] {
                let left = Rc::new(RefCell::new(TreeNode::new(v)));
                node.borrow_mut().left = Some(left.clone());
                queue.push_back(left);
            }
            i += 1;
            if let Some(Some(v)) = vals.get(i).copied() {
                let right = Rc::new(RefCell::new(TreeNode::new(v)));
                node.borrow_mut().right = Some(right.clone());
                queue.push_back(right);
            }
            i += 1;
        }
        Some(root)
    }

    #[test]
    fn example_1() {
        // Input: root = [4,2,7,1,3,6,9]
        // Output: [4,7,2,9,6,3,1]
        let root = from_level_order(&[
            Some(4),
            Some(2),
            Some(7),
            Some(1),
            Some(3),
            Some(6),
            Some(9),
        ]);
        let expected = from_level_order(&[
            Some(4),
            Some(7),
            Some(2),
            Some(9),
            Some(6),
            Some(3),
            Some(1),
        ]);
        assert_eq!(Solution::invert_tree(root), expected);
    }

    #[test]
    fn example_2() {
        // Input: root = [2,1,3]
        // Output: [2,3,1]
        let root = from_level_order(&[Some(2), Some(1), Some(3)]);
        let expected = from_level_order(&[Some(2), Some(3), Some(1)]);
        assert_eq!(Solution::invert_tree(root), expected);
    }

    #[test]
    fn example_3() {
        // Input: root = []
        // Output: []
        let root = from_level_order(&[]);
        let expected = from_level_order(&[]);
        assert_eq!(Solution::invert_tree(root), expected);
    }
}
