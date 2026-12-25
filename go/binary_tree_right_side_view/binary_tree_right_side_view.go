// 199. Binary Tree Right Side View
// https://leetcode.com/problems/binary-tree-right-side-view/

package binary_tree_right_side_view

type TreeNode struct {
	Val   int
	Left  *TreeNode
	Right *TreeNode
}

func rightSideView(root *TreeNode) []int {
	var stack []frame
	var result []int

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
			if depth > len(result) {
				result = append(result, top.node.Val)
			} else {
				result[depth-1] = top.node.Val
			}
			top.lastState = stateLeft

			stack = append(stack, frame{
				node: top.node.Left,
			})
		case stateLeft:
			top.lastState = stateRight
			stack = append(stack, frame{
				node: top.node.Right,
			})
		case stateRight:
			stack = stack[:len(stack)-1]
			depth--
		}
	}

	return result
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
