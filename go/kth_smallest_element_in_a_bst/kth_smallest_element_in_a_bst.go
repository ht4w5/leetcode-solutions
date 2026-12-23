// 230. Kth Smallest Element in a BST
// https://leetcode.com/problems/kth-smallest-element-in-a-bst/

package kth_smallest_element_in_a_bst

type TreeNode struct {
	Val   int
	Left  *TreeNode
	Right *TreeNode
}

func kthSmallest(root *TreeNode, k int) int {
	var stack []frame
	idx := 0

	stack = append(stack, frame{
		node: root,
	})

	for len(stack) != 0 {
		top := &stack[len(stack)-1]
		switch top.lastState {
		case stateInit:
			if top.node == nil {
				stack = stack[:len(stack)-1]
				continue
			}
			top.lastState = stateLeft
			stack = append(stack, frame{
				node: top.node.Left,
			})
		case stateLeft:
			idx++
			if idx == k {
				return top.node.Val
			}

			top.lastState = stateRight
			stack = append(stack, frame{
				node: top.node.Right,
			})
		case stateRight:
			stack = stack[:len(stack)-1]
		}
	}

	panic("unreachable")
}

type frame struct {
	lastState state
	node      *TreeNode
}

type state uint8

const (
	stateInit state = iota
	stateLeft
	stateRight
)
