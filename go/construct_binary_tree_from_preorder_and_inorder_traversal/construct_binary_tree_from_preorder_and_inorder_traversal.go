// 105. Construct Binary Tree from Preorder and Inorder Traversal
// https://leetcode.com/problems/construct-binary-tree-from-preorder-and-inorder-traversal/

package construct_binary_tree_from_preorder_and_inorder_traversal

import (
	"slices"
)

type TreeNode struct {
	Val   int
	Left  *TreeNode
	Right *TreeNode
}

func buildTree(preorder []int, inorder []int) *TreeNode {
	stack := make([]frame, 0, len(preorder))

	stack = append(stack, frame{
		preorder: preorder,
		inorder:  inorder,
	})

	var ret *TreeNode
	for len(stack) > 0 {
		top := &stack[len(stack)-1]

		switch top.lastState {
		case stateInit:
			if len(top.inorder) == 0 {
				ret = nil
				stack = stack[:len(stack)-1]
				continue
			}

			top.lastState = stateLeft
			preorder := top.preorder
			inorder := top.inorder
			val := preorder[0]
			top.node = &TreeNode{
				Val: val,
			}

			mid := slices.Index(inorder, val)
			top.mid = mid

			stack = append(stack, frame{
				preorder: preorder[1 : 1+mid],
				inorder:  inorder[:mid],
			})

		case stateLeft:
			top.lastState = stateRight
			top.node.Left = ret

			mid := top.mid

			stack = append(stack, frame{
				preorder: top.preorder[1+mid:],
				inorder:  top.inorder[mid+1:],
			})

		case stateRight:
			top.node.Right = ret
			ret = top.node

			stack = stack[:len(stack)-1]
		}
	}

	return ret
}

type frame struct {
	node      *TreeNode
	preorder  []int
	inorder   []int
	mid       int
	lastState state
}

type state uint8

const (
	stateInit state = iota
	stateLeft
	stateRight
)
