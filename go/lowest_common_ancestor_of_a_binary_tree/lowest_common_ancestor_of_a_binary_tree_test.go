package lowest_common_ancestor_of_a_binary_tree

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

// findNode returns the node with the given value from the tree.
func findNode(root *TreeNode, val int) *TreeNode {
	if root == nil {
		return nil
	}
	queue := []*TreeNode{root}
	for len(queue) > 0 {
		node := queue[0]
		queue = queue[1:]
		if node.Val == val {
			return node
		}
		if node.Left != nil {
			queue = append(queue, node.Left)
		}
		if node.Right != nil {
			queue = append(queue, node.Right)
		}
	}
	return nil
}

func TestExample1(t *testing.T) {
	defer recoverFail(t)
	// Input: root = [3,5,1,6,2,0,8,null,null,7,4], p = 5, q = 1
	// Output: 3
	root := fromLevelOrder([]*int{
		ptr(3), ptr(5), ptr(1), ptr(6), ptr(2), ptr(0), ptr(8),
		nil, nil, ptr(7), ptr(4),
	})
	p := findNode(root, 5)
	q := findNode(root, 1)
	want := findNode(root, 3)
	if got := lowestCommonAncestor(root, p, q); got != want {
		t.Fatalf("lowestCommonAncestor(root, p = 5, q = 1) = %v, want 3", got)
	}
}

func TestExample2(t *testing.T) {
	defer recoverFail(t)
	// Input: root = [3,5,1,6,2,0,8,null,null,7,4], p = 5, q = 4
	// Output: 5
	root := fromLevelOrder([]*int{
		ptr(3), ptr(5), ptr(1), ptr(6), ptr(2), ptr(0), ptr(8),
		nil, nil, ptr(7), ptr(4),
	})
	p := findNode(root, 5)
	q := findNode(root, 4)
	want := findNode(root, 5)
	if got := lowestCommonAncestor(root, p, q); got != want {
		t.Fatalf("lowestCommonAncestor(root, p = 5, q = 4) = %v, want 5", got)
	}
}

func TestExample3(t *testing.T) {
	defer recoverFail(t)
	// Input: root = [1,2], p = 1, q = 2
	// Output: 1
	root := fromLevelOrder([]*int{ptr(1), ptr(2)})
	p := findNode(root, 1)
	q := findNode(root, 2)
	want := findNode(root, 1)
	if got := lowestCommonAncestor(root, p, q); got != want {
		t.Fatalf("lowestCommonAncestor([1,2], p = 1, q = 2) = %v, want 1", got)
	}
}
