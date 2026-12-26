// 124. Binary Tree Maximum Path Sum
// https://leetcode.com/problems/binary-tree-maximum-path-sum/

package binary_tree_maximum_path_sum

type TreeNode struct {
	Val   int
	Left  *TreeNode
	Right *TreeNode
}

func maxPathSum(root *TreeNode) int {
	var stack []frame

	stack = append(stack, frame{
		node: root,
	})

	maxSum := root.Val
	var ret int
	for len(stack) > 0 {
		top := &stack[len(stack)-1]

		switch top.lastState {
		case stateInit:
			if top.node == nil {
				ret = 0
				stack = stack[:len(stack)-1]
				continue
			}

			top.lastState = stateLeft

			stack = append(stack, frame{
				node: top.node.Left,
			})

		case stateLeft:

			top.lastState = stateRight
			top.leftSum = ret

			stack = append(stack, frame{
				node: top.node.Right,
			})

		case stateRight:
			maxSum = max(maxSum, max(top.leftSum, 0)+max(ret, 0)+top.node.Val)
			ret = max(top.leftSum, ret, 0) + top.node.Val
			stack = stack[:len(stack)-1]
		}
	}

	return maxSum
}

type frame struct {
	node      *TreeNode
	leftSum   int
	lastState state
}

type state uint8

const (
	stateInit state = iota
	stateLeft
	stateRight
)
