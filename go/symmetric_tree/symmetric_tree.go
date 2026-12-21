// 101. Symmetric Tree
// https://leetcode.com/problems/symmetric-tree/

package symmetric_tree

type TreeNode struct {
	Val   int
	Left  *TreeNode
	Right *TreeNode
}

func isSymmetric(root *TreeNode) bool {
	var stack []frame

	stack = append(stack, frame{
		a:         root.Left,
		b:         root.Right,
		lastState: stateInit,
	})

	for len(stack) > 0 {
		top := &stack[len(stack)-1]

		switch top.lastState {
		case stateInit:
			if top.a == nil {
				if top.b == nil {
					stack = stack[:len(stack)-1]
					continue
				} else {
					return false
				}
			} else {
				if top.b == nil {
					return false
				} else if top.a.Val != top.b.Val {
					return false
				}
			}
			top.lastState = stateLeft
			stack = append(stack, frame{
				a:         top.a.Left,
				b:         top.b.Right,
				lastState: stateInit,
			})
			continue
		case stateLeft:
			top.lastState = stateRight
			stack = append(stack, frame{
				a:         top.a.Right,
				b:         top.b.Left,
				lastState: stateInit,
			})
			continue
		case stateRight:
			stack = stack[:len(stack)-1]
		}
	}

	return true
}

type frame struct {
	a         *TreeNode
	b         *TreeNode
	lastState state
}

type state uint8

const (
	stateInit state = iota
	stateLeft
	stateRight
)
