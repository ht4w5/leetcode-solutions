// 108. Convert Sorted Array to Binary Search Tree
// https://leetcode.com/problems/convert-sorted-array-to-binary-search-tree/

package convert_sorted_array_to_binary_search_tree

type TreeNode struct {
	Val   int
	Left  *TreeNode
	Right *TreeNode
}

func sortedArrayToBST(nums []int) *TreeNode {
	var stack []frame

	root := &TreeNode{}

	stack = append(stack, frame{
		node: root,
		nums: nums,
	})

	var ret bool
	for len(stack) > 0 {
		top := &stack[len(stack)-1]

		switch top.lastState {
		case stateInit:
			if len(top.nums) == 0 {
				ret = false
				stack = stack[:len(stack)-1]
				continue
			}

			top.lastState = stateLeft
			mid := len(top.nums) / 2
			top.node.Val = top.nums[mid]
			top.node.Left = &TreeNode{}
			stack = append(stack, frame{
				node: top.node.Left,
				nums: top.nums[:mid],
			})
			continue
		case stateLeft:
			top.lastState = stateRight
			mid := len(top.nums) / 2
			if !ret {
				top.node.Left = nil
			}
			top.node.Right = &TreeNode{}
			stack = append(stack, frame{
				node: top.node.Right,
				nums: top.nums[mid+1:],
			})
			continue
		case stateRight:
			if !ret {
				top.node.Right = nil
			}
			ret = true
			stack = stack[:len(stack)-1]
		}
	}

	return root
}

type frame struct {
	node      *TreeNode
	nums      []int
	lastState state
}

type state uint8

const (
	stateInit state = iota
	stateLeft
	stateRight
)
