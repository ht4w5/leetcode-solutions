//! 101. Symmetric Tree
//! <https://leetcode.com/problems/symmetric-tree/>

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
    pub fn is_symmetric(root: Option<Rc<RefCell<TreeNode>>>) -> bool {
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
        // Input: root = [1,2,2,3,4,4,3]
        // Output: true
        let root = from_level_order(&[
            Some(1),
            Some(2),
            Some(2),
            Some(3),
            Some(4),
            Some(4),
            Some(3),
        ]);
        assert_eq!(Solution::is_symmetric(root), true);
    }

    #[test]
    fn example_2() {
        // Input: root = [1,2,2,null,3,null,3]
        // Output: false
        let root = from_level_order(&[
            Some(1),
            Some(2),
            Some(2),
            None,
            Some(3),
            None,
            Some(3),
        ]);
        assert_eq!(Solution::is_symmetric(root), false);
    }
}
