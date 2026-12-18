package swap_nodes_in_pairs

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
	// Input: head = [1,2,3,4]
	// Output: [2,1,4,3]
	want := []int{2, 1, 4, 3}
	if got := toSlice(swapPairs(fromSlice([]int{1, 2, 3, 4}))); !equalInts(got, want) {
		t.Fatalf("swapPairs([1,2,3,4]) = %v, want %v", got, want)
	}
}

func TestExample2(t *testing.T) {
	defer recoverFail(t)
	// Input: head = []
	// Output: []
	want := []int{}
	if got := toSlice(swapPairs(fromSlice([]int{}))); !equalInts(got, want) {
		t.Fatalf("swapPairs([]) = %v, want %v", got, want)
	}
}

func TestExample3(t *testing.T) {
	defer recoverFail(t)
	// Input: head = [1]
	// Output: [1]
	want := []int{1}
	if got := toSlice(swapPairs(fromSlice([]int{1}))); !equalInts(got, want) {
		t.Fatalf("swapPairs([1]) = %v, want %v", got, want)
	}
}

func TestExample4(t *testing.T) {
	defer recoverFail(t)
	// Input: head = [1,2,3]
	// Output: [2,1,3]
	want := []int{2, 1, 3}
	if got := toSlice(swapPairs(fromSlice([]int{1, 2, 3}))); !equalInts(got, want) {
		t.Fatalf("swapPairs([1,2,3]) = %v, want %v", got, want)
	}
}
