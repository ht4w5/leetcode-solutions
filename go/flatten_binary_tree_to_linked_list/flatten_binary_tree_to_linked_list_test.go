package flatten_binary_tree_to_linked_list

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
	// Input: root = [1,2,5,3,4,null,6]
	// Output: [1,null,2,null,3,null,4,null,5,null,6]
	root := fromLevelOrder([]*int{
		ptr(1), ptr(2), ptr(5), ptr(3), ptr(4), nil, ptr(6),
	})
	want := fromLevelOrder([]*int{
		ptr(1), nil, ptr(2), nil, ptr(3), nil, ptr(4), nil, ptr(5), nil, ptr(6),
	})
	flatten(root)
	if !reflect.DeepEqual(root, want) {
		t.Fatalf("flatten([1,2,5,3,4,null,6]) = %v, want [1,null,2,null,3,null,4,null,5,null,6]", root)
	}
}

func TestExample2(t *testing.T) {
	defer recoverFail(t)
	// Input: root = []
	// Output: []
	root := fromLevelOrder(nil)
	want := fromLevelOrder(nil)
	flatten(root)
	if !reflect.DeepEqual(root, want) {
		t.Fatalf("flatten([]) = %v, want []", root)
	}
}

func TestExample3(t *testing.T) {
	defer recoverFail(t)
	// Input: root = [0]
	// Output: [0]
	root := fromLevelOrder([]*int{ptr(0)})
	want := fromLevelOrder([]*int{ptr(0)})
	flatten(root)
	if !reflect.DeepEqual(root, want) {
		t.Fatalf("flatten([0]) = %v, want [0]", root)
	}
}
