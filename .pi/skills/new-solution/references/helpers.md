# ListNode / TreeNode scaffolding

Paste the struct LeetCode declares at the top of the file (before `struct Solution;`), then the matching builders inside `mod tests`. All of it compiles against a `todo!()` body and fails red like any other example test.

## Linked list

Struct (as LeetCode declares it):

```rust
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
```

Builders inside `mod tests` — `from_vec` for pasted inputs like `head = [1,2,3]`, `to_vec` so output assertions read as the pasted `[3,2,1]` and fail legibly:

```rust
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
```

Typical assertion:

```rust
// Input: head = [1,2,3,4,5]
// Output: [5,4,3,2,1]
assert_eq!(
    to_vec(Solution::reverse_list(from_vec(&[1, 2, 3, 4, 5]))),
    vec![5, 4, 3, 2, 1]
);
```

## Binary tree

Struct (as LeetCode declares it):

```rust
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
```

Builder inside `mod tests` — turns the pasted level-order notation (`[3,9,20,null,null,15,7]`) into `Some`/`None` literals and builds the tree:

```rust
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
```

Tree outputs compare directly: `Option<Rc<RefCell<TreeNode>>>` is `PartialEq` through to the leaves, so build the expected tree with the same helper and `assert_eq!` against it. Typical assertion:

```rust
// Input: root = [3,9,20,null,null,15,7]
// Output: 3
let root = from_level_order(&[
    Some(3),
    Some(9),
    Some(20),
    None,
    None,
    Some(15),
    Some(7),
]);
assert_eq!(Solution::max_depth(root), 3);
```
