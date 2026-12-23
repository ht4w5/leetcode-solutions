package validate_binary_search_tree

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
	// Input: root = [2,1,3]
	// Output: true
	root := fromLevelOrder([]*int{ptr(2), ptr(1), ptr(3)})
	want := true
	if got := isValidBST(root); got != want {
		t.Fatalf("isValidBST([2,1,3]) = %v, want %v", got, want)
	}
}

func TestExample2(t *testing.T) {
	defer recoverFail(t)
	// Input: root = [5,1,4,null,null,3,6]
	// Output: false
	root := fromLevelOrder([]*int{
		ptr(5), ptr(1), ptr(4), nil, nil, ptr(3), ptr(6),
	})
	want := false
	if got := isValidBST(root); got != want {
		t.Fatalf("isValidBST([5,1,4,null,null,3,6]) = %v, want %v", got, want)
	}
}
