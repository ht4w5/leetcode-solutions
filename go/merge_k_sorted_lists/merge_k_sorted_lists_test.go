package merge_k_sorted_lists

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
	// Input: lists = [[1,4,5],[1,3,4],[2,6]]
	// Output: [1,1,2,3,4,4,5,6]
	want := []int{1, 1, 2, 3, 4, 4, 5, 6}
	lists := []*ListNode{
		fromSlice([]int{1, 4, 5}),
		fromSlice([]int{1, 3, 4}),
		fromSlice([]int{2, 6}),
	}
	if got := toSlice(mergeKLists(lists)); !equalInts(got, want) {
		t.Fatalf("mergeKLists([[1,4,5],[1,3,4],[2,6]]) = %v, want %v", got, want)
	}
}

func TestExample2(t *testing.T) {
	defer recoverFail(t)
	// Input: lists = []
	// Output: []
	want := []int{}
	if got := toSlice(mergeKLists([]*ListNode{})); !equalInts(got, want) {
		t.Fatalf("mergeKLists([]) = %v, want %v", got, want)
	}
}

func TestExample3(t *testing.T) {
	defer recoverFail(t)
	// Input: lists = [[]]
	// Output: []
	want := []int{}
	if got := toSlice(mergeKLists([]*ListNode{fromSlice([]int{})})); !equalInts(got, want) {
		t.Fatalf("mergeKLists([[]]) = %v, want %v", got, want)
	}
}
