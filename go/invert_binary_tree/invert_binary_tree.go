// 226. Invert Binary Tree
// https://leetcode.com/problems/invert-binary-tree/

package invert_binary_tree

type TreeNode struct {
	Val   int
	Left  *TreeNode
	Right *TreeNode
}

func invertTree(root *TreeNode) *TreeNode {
	var stack []stackFrame

	stack = append(stack, stackFrame{
		node:      root,
		lastState: stateInit,
	})

	var ret *TreeNode
	for len(stack) > 0 {
		top := &stack[len(stack)-1]
		if top.node == nil {
			ret = nil
			stack = stack[:len(stack)-1]
			continue
		}

		switch top.lastState {
		case stateInit:
			top.lastState = stateLeft
			stack = append(stack, stackFrame{
				node:      top.node.Left,
				lastState: stateInit,
			})
			continue
		case stateLeft:
			top.lastState = stateRight
			right := top.node.Right
			top.node.Right = ret
			stack = append(stack, stackFrame{
				node:      right,
				lastState: stateInit,
			})
			continue
		case stateRight:
			top.node.Left = ret
			ret = top.node
			stack = stack[:len(stack)-1]
			continue
		}
	}

	return root
}

type stackFrame struct {
	node      *TreeNode
	lastState state
}

type state uint8

const (
	stateInit state = iota
	stateLeft
	stateRight
)
