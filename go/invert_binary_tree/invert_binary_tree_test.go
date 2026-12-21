package invert_binary_tree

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
	// Input: root = [4,2,7,1,3,6,9]
	// Output: [4,7,2,9,6,3,1]
	root := fromLevelOrder([]*int{
		ptr(4), ptr(2), ptr(7), ptr(1), ptr(3), ptr(6), ptr(9),
	})
	want := fromLevelOrder([]*int{
		ptr(4), ptr(7), ptr(2), ptr(9), ptr(6), ptr(3), ptr(1),
	})
	if got := invertTree(root); !reflect.DeepEqual(got, want) {
		t.Fatalf("invertTree([4,2,7,1,3,6,9]) = %v, want [4,7,2,9,6,3,1]", got)
	}
}

func TestExample2(t *testing.T) {
	defer recoverFail(t)
	// Input: root = [2,1,3]
	// Output: [2,3,1]
	root := fromLevelOrder([]*int{ptr(2), ptr(1), ptr(3)})
	want := fromLevelOrder([]*int{ptr(2), ptr(3), ptr(1)})
	if got := invertTree(root); !reflect.DeepEqual(got, want) {
		t.Fatalf("invertTree([2,1,3]) = %v, want [2,3,1]", got)
	}
}

func TestExample3(t *testing.T) {
	defer recoverFail(t)
	// Input: root = []
	// Output: []
	root := fromLevelOrder(nil)
	want := fromLevelOrder(nil)
	if got := invertTree(root); !reflect.DeepEqual(got, want) {
		t.Fatalf("invertTree([]) = %v, want []", got)
	}
}
