package path_sum_iii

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
	// Input: root = [10,5,-3,3,2,null,11,3,-2,null,1], targetSum = 8
	// Output: 3
	root := fromLevelOrder([]*int{ptr(10), ptr(5), ptr(-3), ptr(3), ptr(2), nil, ptr(11), ptr(3), ptr(-2), nil, ptr(1)})
	if got := pathSum(root, 8); got != 3 {
		t.Fatalf("pathSum([10,5,-3,3,2,null,11,3,-2,null,1], 8) = %v, want 3", got)
	}
}

func TestExample2(t *testing.T) {
	defer recoverFail(t)
	// Input: root = [5,4,8,11,null,13,4,7,2,null,null,5,1], targetSum = 22
	// Output: 3
	root := fromLevelOrder([]*int{ptr(5), ptr(4), ptr(8), ptr(11), nil, ptr(13), ptr(4), ptr(7), ptr(2), nil, nil, ptr(5), ptr(1)})
	if got := pathSum(root, 22); got != 3 {
		t.Fatalf("pathSum([5,4,8,11,null,13,4,7,2,null,null,5,1], 22) = %v, want 3", got)
	}
}
