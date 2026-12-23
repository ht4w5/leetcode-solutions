package kth_smallest_element_in_a_bst

import "testing"

// recoverFail turns the scaffold's panic("not yet implemented") into a per-test
// failure, so every example reports red instead of aborting the test binary.
func recoverFail(t *testing.T) {
	t.Helper()
	if r := recover(); r != nil {
		t.Fatal(r)
	}
}

func ptr(v int) *int {
	return &v
}

// fromLevelOrder builds the tree from LeetCode's level-order notation.
func fromLevelOrder(vals []*int) *TreeNode {
	if len(vals) == 0 || vals[0] == nil {
		return nil
	}
	root := &TreeNode{Val: *vals[0]}
	queue := []*TreeNode{root}
	i := 1
	for len(queue) > 0 && i < len(vals) {
		node := queue[0]
		queue = queue[1:]
		if i < len(vals) {
			if vals[i] != nil {
				node.Left = &TreeNode{Val: *vals[i]}
				queue = append(queue, node.Left)
			}
			i++
		}
		if i < len(vals) {
			if vals[i] != nil {
				node.Right = &TreeNode{Val: *vals[i]}
				queue = append(queue, node.Right)
			}
			i++
		}
	}
	return root
}

func TestExample1(t *testing.T) {
	defer recoverFail(t)
	// Input: root = [3,1,4,null,2], k = 1
	// Output: 1
	root := fromLevelOrder([]*int{ptr(3), ptr(1), ptr(4), nil, ptr(2)})
	if got := kthSmallest(root, 1); got != 1 {
		t.Fatalf("kthSmallest([3,1,4,null,2], 1) = %v, want 1", got)
	}
}

func TestExample2(t *testing.T) {
	defer recoverFail(t)
	// Input: root = [5,3,6,2,4,null,null,1], k = 3
	// Output: 3
	root := fromLevelOrder([]*int{ptr(5), ptr(3), ptr(6), ptr(2), ptr(4), nil, nil, ptr(1)})
	if got := kthSmallest(root, 3); got != 3 {
		t.Fatalf("kthSmallest([5,3,6,2,4,null,null,1], 3) = %v, want 3", got)
	}
}
