// 543. Diameter of Binary Tree
// https://leetcode.com/problems/diameter-of-binary-tree/

package diameter_of_binary_tree

type TreeNode struct {
	Val   int
	Left  *TreeNode
	Right *TreeNode
}

func diameterOfBinaryTree(root *TreeNode) int {
	var stack []frame

	stack = append(stack, frame{
		node: root,
	})

	maxDiameter := 0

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
			continue
		case stateLeft:
			top.lastState = stateRight
			top.leftMaxDepth = ret
			stack = append(stack, frame{
				node: top.node.Right,
			})
			continue
		case stateRight:
			maxDiameter = max(maxDiameter, top.leftMaxDepth+ret)
			ret = max(top.leftMaxDepth, ret) + 1
			stack = stack[:len(stack)-1]
		}
	}

	return maxDiameter
}

type frame struct {
	node         *TreeNode
	leftMaxDepth int
	lastState    state
}

type state uint8

const (
	stateInit state = iota
	stateLeft
	stateRight
)
