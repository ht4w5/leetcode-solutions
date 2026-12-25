// 114. Flatten Binary Tree to Linked List
// https://leetcode.com/problems/flatten-binary-tree-to-linked-list/

package flatten_binary_tree_to_linked_list

type TreeNode struct {
	Val   int
	Left  *TreeNode
	Right *TreeNode
}

func flatten(root *TreeNode) {
	var stack []frame

	var tail *TreeNode

	stack = append(stack, frame{
		node: root,
	})

	for len(stack) > 0 {
		top := &stack[len(stack)-1]

		switch top.lastState {
		case stateInit:
			if top.node == nil {
				stack = stack[:len(stack)-1]
				continue
			}

			top.lastState = stateRight // Reverse pre-order.

			stack = append(stack, frame{
				node: top.node.Right,
			})

		case stateRight:

			top.lastState = stateLeft

			stack = append(stack, frame{
				node: top.node.Left,
			})

		case stateLeft:
			top.node.Right = tail
			top.node.Left = nil
			tail = top.node
			stack = stack[:len(stack)-1]
		}
	}
}

type frame struct {
	node      *TreeNode
	lastState state
}

type state uint8

const (
	stateInit state = iota
	stateLeft
	stateRight
)
