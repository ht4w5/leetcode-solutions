package convert_sorted_array_to_binary_search_tree

import (
	"reflect"
	"testing"
)

// recoverFail turns the scaffold's panic("not yet implemented") into a per-test
// failure, so every example reports red instead of aborting the test binary.
func recoverFail(t *testing.T) {
	t.Helper()
	if r := recover(); r != nil {
		t.Fatal(r)
	}
}

func inorder(root *TreeNode) []int {
	var out []int
	var walk func(*TreeNode)
	walk = func(node *TreeNode) {
		if node == nil {
			return
		}
		walk(node.Left)
		out = append(out, node.Val)
		walk(node.Right)
	}
	walk(root)
	return out
}

func heightIfBalanced(root *TreeNode) (int, bool) {
	if root == nil {
		return 0, true
	}
	left, ok := heightIfBalanced(root.Left)
	if !ok {
		return 0, false
	}
	right, ok := heightIfBalanced(root.Right)
	if !ok {
		return 0, false
	}
	if left-right > 1 || right-left > 1 {
		return 0, false
	}
	if left > right {
		return left + 1, true
	}
	return right + 1, true
}

// assertHeightBalancedBST checks the acceptance criterion: the tree is a
// height-balanced BST whose in-order traversal equals nums.
func assertHeightBalancedBST(t *testing.T, got *TreeNode, nums []int) {
	t.Helper()
	if got == nil {
		t.Fatalf("sortedArrayToBST(%v) = nil, want a height-balanced BST", nums)
	}
	if inorderSeq := inorder(got); !reflect.DeepEqual(inorderSeq, nums) {
		t.Fatalf("sortedArrayToBST(%v) in-order = %v, want %v", nums, inorderSeq, nums)
	}
	if _, ok := heightIfBalanced(got); !ok {
		t.Fatalf("sortedArrayToBST(%v) = %v, want a height-balanced BST", nums, got)
	}
}

func TestExample1(t *testing.T) {
	defer recoverFail(t)
	// Input: nums = [-10,-3,0,5,9]
	// Output: [0,-3,9,-10,null,5]
	// any height-balanced BST is accepted
	nums := []int{-10, -3, 0, 5, 9}
	assertHeightBalancedBST(t, sortedArrayToBST(nums), nums)
}

func TestExample2(t *testing.T) {
	defer recoverFail(t)
	// Input: nums = [1,3]
	// Output: [3,1]
	// any height-balanced BST is accepted
	nums := []int{1, 3}
	assertHeightBalancedBST(t, sortedArrayToBST(nums), nums)
}
