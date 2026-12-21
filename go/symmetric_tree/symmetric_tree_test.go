package symmetric_tree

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
	// Input: root = [1,2,2,3,4,4,3]
	// Output: true
	root := fromLevelOrder([]*int{
		ptr(1), ptr(2), ptr(2), ptr(3), ptr(4), ptr(4), ptr(3),
	})
	if got := isSymmetric(root); got != true {
		t.Fatalf("isSymmetric([1,2,2,3,4,4,3]) = %v, want true", got)
	}
}

func TestExample2(t *testing.T) {
	defer recoverFail(t)
	// Input: root = [1,2,2,null,3,null,3]
	// Output: false
	root := fromLevelOrder([]*int{
		ptr(1), ptr(2), ptr(2), nil, ptr(3), nil, ptr(3),
	})
	if got := isSymmetric(root); got != false {
		t.Fatalf("isSymmetric([1,2,2,null,3,null,3]) = %v, want false", got)
	}
}
