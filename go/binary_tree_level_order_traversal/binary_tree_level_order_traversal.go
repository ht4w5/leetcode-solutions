// 102. Binary Tree Level Order Traversal
// https://leetcode.com/problems/binary-tree-level-order-traversal/

package binary_tree_level_order_traversal

type TreeNode struct {
	Val   int
	Left  *TreeNode
	Right *TreeNode
}

func levelOrder(root *TreeNode) [][]int {
	var stack []frame

	var values [][]int

	stack = append(stack, frame{
		node: root,
	})

	depth := 0
	for len(stack) > 0 {
		top := &stack[len(stack)-1]

		switch top.lastState {
		case stateInit:
			if top.node == nil {
				stack = stack[:len(stack)-1]
				continue
			}

			depth++
			if depth > len(values) {
				values = append(values, nil)
			}
			values[depth-1] = append(values[depth-1], top.node.Val)
			top.lastState = stateLeft
			stack = append(stack, frame{
				node: top.node.Left,
			})
			continue
		case stateLeft:
			top.lastState = stateRight
			stack = append(stack, frame{
				node: top.node.Right,
			})
			continue
		case stateRight:
			depth--
			stack = stack[:len(stack)-1]
		}
	}

	return values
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
