// 104. Maximum Depth of Binary Tree
// https://leetcode.com/problems/maximum-depth-of-binary-tree/

package maximum_depth_of_binary_tree

type TreeNode struct {
	Val   int
	Left  *TreeNode
	Right *TreeNode
}

func maxDepth(root *TreeNode) int {
	var stack []stackFrame

	stack = append(stack, stackFrame{
		node:      root,
		lastState: stateInit,
	})

	maxD := 0
	d := 0

	for len(stack) > 0 {
		top := &stack[len(stack)-1]
		if top.node == nil {
			stack = stack[:len(stack)-1]
			continue
		}

		switch top.lastState {
		case stateInit:
			d += 1
			maxD = max(maxD, d)
			top.lastState = stateLeft
			stack = append(stack, stackFrame{
				node:      top.node.Left,
				lastState: stateInit,
			})
			continue
		case stateLeft:
			top.lastState = stateRight
			stack = append(stack, stackFrame{
				node:      top.node.Right,
				lastState: stateInit,
			})
			continue
		case stateRight:
			stack = stack[:len(stack)-1]
			d -= 1
			continue
		}
	}

	return maxD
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
