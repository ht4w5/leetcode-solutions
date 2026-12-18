package remove_nth_node_from_end_of_list

import "testing"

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
	// Input: head = [1,2,3,4,5], n = 2
	// Output: [1,2,3,5]
	want := []int{1, 2, 3, 5}
	if got := toSlice(removeNthFromEnd(fromSlice([]int{1, 2, 3, 4, 5}), 2)); !equalInts(got, want) {
		t.Fatalf("removeNthFromEnd([1,2,3,4,5], 2) = %v, want %v", got, want)
	}
}

func TestExample2(t *testing.T) {
	// Input: head = [1], n = 1
	// Output: []
	want := []int{}
	if got := toSlice(removeNthFromEnd(fromSlice([]int{1}), 1)); !equalInts(got, want) {
		t.Fatalf("removeNthFromEnd([1], 1) = %v, want %v", got, want)
	}
}

func TestExample3(t *testing.T) {
	// Input: head = [1,2], n = 1
	// Output: [1]
	want := []int{1}
	if got := toSlice(removeNthFromEnd(fromSlice([]int{1, 2}), 1)); !equalInts(got, want) {
		t.Fatalf("removeNthFromEnd([1,2], 1) = %v, want %v", got, want)
	}
}
