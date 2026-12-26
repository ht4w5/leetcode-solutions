// 437. Path Sum III
// https://leetcode.com/problems/path-sum-iii/

package path_sum_iii

type TreeNode struct {
	Val   int
	Left  *TreeNode
	Right *TreeNode
}

func pathSum(root *TreeNode, targetSum int) int {
	var stack []frame

	pfxSumMap := map[int]int{0: 1}

	stack = append(stack, frame{
		node: root,
	})

	numPaths := 0
	pfxSum := 0

	for len(stack) > 0 {
		top := &stack[len(stack)-1]

		switch top.lastState {
		case stateInit:
			if top.node == nil {
				stack = stack[:len(stack)-1]
				continue
			}

			top.lastState = stateLeft
			pfxSum += top.node.Val
			numPaths += pfxSumMap[pfxSum-targetSum]
			pfxSumMap[pfxSum]++

			stack = append(stack, frame{
				node: top.node.Left,
			})

		case stateLeft:
			top.lastState = stateRight

			stack = append(stack, frame{
				node: top.node.Right,
			})

		case stateRight:
			pfxSumMap[pfxSum]--
			pfxSum -= top.node.Val

			stack = stack[:len(stack)-1]
		}
	}

	return numPaths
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
