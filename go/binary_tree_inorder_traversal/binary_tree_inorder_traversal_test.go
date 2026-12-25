package binary_tree_inorder_traversal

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
	// Input: root = [1,null,2,3]
	// Output: [1,3,2]
	root := fromLevelOrder([]*int{ptr(1), nil, ptr(2), ptr(3)})
	want := []int{1, 3, 2}
	if got := inorderTraversal(root); !reflect.DeepEqual(got, want) {
		t.Fatalf("inorderTraversal([1,null,2,3]) = %v, want %v", got, want)
	}
}

func TestExample2(t *testing.T) {
	defer recoverFail(t)
	// Input: root = [1,2,3,4,5,null,8,null,null,6,7,9]
	// Output: [4,2,6,5,7,1,3,9,8]
	root := fromLevelOrder([]*int{
		ptr(1), ptr(2), ptr(3), ptr(4), ptr(5), nil, ptr(8),
		nil, nil, ptr(6), ptr(7), ptr(9),
	})
	want := []int{4, 2, 6, 5, 7, 1, 3, 9, 8}
	if got := inorderTraversal(root); !reflect.DeepEqual(got, want) {
		t.Fatalf("inorderTraversal([1,2,3,4,5,null,8,null,null,6,7,9]) = %v, want %v", got, want)
	}
}

func TestExample3(t *testing.T) {
	defer recoverFail(t)
	// Input: root = []
	// Output: []
	root := fromLevelOrder([]*int{})
	// empty output accepts nil or []int{}
	if got := inorderTraversal(root); len(got) != 0 {
		t.Fatalf("inorderTraversal([]) = %v, want []", got)
	}
}

func TestExample4(t *testing.T) {
	defer recoverFail(t)
	// Input: root = [1]
	// Output: [1]
	root := fromLevelOrder([]*int{ptr(1)})
	want := []int{1}
	if got := inorderTraversal(root); !reflect.DeepEqual(got, want) {
		t.Fatalf("inorderTraversal([1]) = %v, want %v", got, want)
	}
}
