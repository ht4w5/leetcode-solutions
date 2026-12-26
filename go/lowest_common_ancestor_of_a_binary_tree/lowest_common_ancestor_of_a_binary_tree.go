// 236. Lowest Common Ancestor of a Binary Tree
// https://leetcode.com/problems/lowest-common-ancestor-of-a-binary-tree/

package lowest_common_ancestor_of_a_binary_tree

type TreeNode struct {
	Val   int
	Left  *TreeNode
	Right *TreeNode
}

func lowestCommonAncestor(root, p, q *TreeNode) *TreeNode {
	var stack []frame

	stack = append(stack, frame{node: root})

	var r ret
	for len(stack) > 0 {
		top := &stack[len(stack)-1]

		switch top.lastState {
		case stateInit:
			if top.node == nil {
				r = ret{}
				stack = stack[:len(stack)-1]
				continue
			}

			top.lastState = stateLeft

			stack = append(stack, frame{
				node: top.node.Left,
			})

		case stateLeft:

			top.lastState = stateRight
			top.leftRet = r

			stack = append(stack, frame{
				node: top.node.Right,
			})

		case stateRight:
			r.p = r.p || top.leftRet.p || top.node == p
			r.q = r.q || top.leftRet.q || top.node == q

			if r.p && r.q {
				return top.node
			}

			stack = stack[:len(stack)-1]
		}
	}

	panic("unreachable")
}

type ret struct {
	p bool
	q bool
}

type frame struct {
	node      *TreeNode
	lastState state
	leftRet   ret
}

type state uint8

const (
	stateInit state = iota
	stateLeft
	stateRight
)
