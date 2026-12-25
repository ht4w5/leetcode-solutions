package binary_tree_right_side_view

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
	// Input: root = [1,2,3,null,5,null,4]
	// Output: [1,3,4]
	root := fromLevelOrder([]*int{ptr(1), ptr(2), ptr(3), nil, ptr(5), nil, ptr(4)})
	want := []int{1, 3, 4}
	if got := rightSideView(root); !reflect.DeepEqual(got, want) {
		t.Fatalf("rightSideView([1,2,3,null,5,null,4]) = %v, want %v", got, want)
	}
}

func TestExample2(t *testing.T) {
	defer recoverFail(t)
	// Input: root = [1,2,3,4,null,null,null,5]
	// Output: [1,3,4,5]
	root := fromLevelOrder([]*int{ptr(1), ptr(2), ptr(3), ptr(4), nil, nil, nil, ptr(5)})
	want := []int{1, 3, 4, 5}
	if got := rightSideView(root); !reflect.DeepEqual(got, want) {
		t.Fatalf("rightSideView([1,2,3,4,null,null,null,5]) = %v, want %v", got, want)
	}
}

func TestExample3(t *testing.T) {
	defer recoverFail(t)
	// Input: root = [1,null,3]
	// Output: [1,3]
	root := fromLevelOrder([]*int{ptr(1), nil, ptr(3)})
	want := []int{1, 3}
	if got := rightSideView(root); !reflect.DeepEqual(got, want) {
		t.Fatalf("rightSideView([1,null,3]) = %v, want %v", got, want)
	}
}

func TestExample4(t *testing.T) {
	defer recoverFail(t)
	// Input: root = []
	// Output: []
	root := fromLevelOrder([]*int{})
	// empty output accepts nil or []int{}
	if got := rightSideView(root); len(got) != 0 {
		t.Fatalf("rightSideView([]) = %v, want []", got)
	}
}
