// 98. Validate Binary Search Tree
// https://leetcode.com/problems/validate-binary-search-tree/

package validate_binary_search_tree

import "math"

type TreeNode struct {
	Val   int
	Left  *TreeNode
	Right *TreeNode
}

func isValidBST(root *TreeNode) bool {
	var stack []frame

	stack = append(stack, frame{
		node:   root,
		minVal: math.MinInt,
		maxVal: math.MaxInt,
	})

	for len(stack) > 0 {
		top := &stack[len(stack)-1]

		switch top.lastState {
		case stateInit:
			if top.node == nil {
				stack = stack[:len(stack)-1]
				continue
			}
			if top.node.Val <= top.minVal || top.node.Val >= top.maxVal {
				return false
			}

			top.lastState = stateLeft
			stack = append(stack, frame{
				node:   top.node.Left,
				minVal: top.minVal,
				maxVal: top.node.Val,
			})
			continue
		case stateLeft:
			top.lastState = stateRight
			stack = append(stack, frame{
				node:   top.node.Right,
				minVal: top.node.Val,
				maxVal: top.maxVal,
			})
			continue

		case stateRight:
			stack = stack[:len(stack)-1]
		}
	}

	return true
}

type frame struct {
	node      *TreeNode
	maxVal    int
	minVal    int
	lastState state
}

type state uint8

const (
	stateInit state = iota
	stateLeft
	stateRight
)
