package reverse_nodes_in_k_group

import "testing"

func recoverFail(t *testing.T) {
	t.Helper()
	if r := recover(); r != nil {
		t.Fatal(r)
	}
}

func fromSlice(vals []int) *ListNode {
	var head *ListNode
	for i := len(vals) - 1; i >= 0; i-- {
		head = &ListNode{Val: vals[i], Next: head}
	}
	return head
}

func toSlice(head *ListNode) []int {
	out := []int{}
	for head != nil {
		out = append(out, head.Val)
		head = head.Next
	}
	return out
}

func equalInts(a, b []int) bool {
	if len(a) != len(b) {
		return false
	}
	for i := range a {
		if a[i] != b[i] {
			return false
		}
	}
	return true
}

func TestExample1(t *testing.T) {
	defer recoverFail(t)
	// Input: head = [1,2,3,4,5], k = 2
	// Output: [2,1,4,3,5]
	want := []int{2, 1, 4, 3, 5}
	if got := toSlice(reverseKGroup(fromSlice([]int{1, 2, 3, 4, 5}), 2)); !equalInts(got, want) {
		t.Fatalf("reverseKGroup([1,2,3,4,5], 2) = %v, want %v", got, want)
	}
}

func TestExample2(t *testing.T) {
	defer recoverFail(t)
	// Input: head = [1,2,3,4,5], k = 3
	// Output: [3,2,1,4,5]
	want := []int{3, 2, 1, 4, 5}
	if got := toSlice(reverseKGroup(fromSlice([]int{1, 2, 3, 4, 5}), 3)); !equalInts(got, want) {
		t.Fatalf("reverseKGroup([1,2,3,4,5], 3) = %v, want %v", got, want)
	}
}
