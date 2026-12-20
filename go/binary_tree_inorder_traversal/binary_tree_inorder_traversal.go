// 94. Binary Tree Inorder Traversal
// https://leetcode.com/problems/binary-tree-inorder-traversal/

package binary_tree_inorder_traversal

type TreeNode struct {
	Val   int
	Left  *TreeNode
	Right *TreeNode
}

func inorderTraversal(root *TreeNode) []int {
	results := make([]int, 0)
	var stack []stackFrame

	stack = append(stack, stackFrame{
		lastState: stateInit,
		node:      root,
	})

	// Conventions:
	// Caller sets lastState before "calling" and pushes stack frame.
	// Callee pops stack frame.
	for len(stack) != 0 {
		top := &stack[len(stack)-1]
		switch top.lastState {
		case stateInit:
			if top.node == nil {
				stack = stack[:len(stack)-1]
				continue
			}
			top.lastState = stateLeft
			stack = append(stack, stackFrame{
				lastState: stateInit,
				node:      top.node.Left,
			})
		case stateLeft:
			top.lastState = stateRight
			results = append(results, top.node.Val)
			stack = append(stack, stackFrame{
				lastState: stateInit,
				node:      top.node.Right,
			})
		case stateRight:
			stack = stack[:len(stack)-1]
		}
	}

	return results
}

type stackFrame struct {
	lastState state
	node      *TreeNode
}

type state uint8

const (
	stateInit state = iota
	stateLeft
	stateRight
)
