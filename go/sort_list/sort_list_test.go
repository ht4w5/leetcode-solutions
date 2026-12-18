package sort_list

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
	// Input: head = [4,2,1,3]
	// Output: [1,2,3,4]
	want := []int{1, 2, 3, 4}
	if got := toSlice(sortList(fromSlice([]int{4, 2, 1, 3}))); !equalInts(got, want) {
		t.Fatalf("sortList([4,2,1,3]) = %v, want %v", got, want)
	}
}

func TestExample2(t *testing.T) {
	defer recoverFail(t)
	// Input: head = [-1,5,3,4,0]
	// Output: [-1,0,3,4,5]
	want := []int{-1, 0, 3, 4, 5}
	if got := toSlice(sortList(fromSlice([]int{-1, 5, 3, 4, 0}))); !equalInts(got, want) {
		t.Fatalf("sortList([-1,5,3,4,0]) = %v, want %v", got, want)
	}
}

func TestExample3(t *testing.T) {
	defer recoverFail(t)
	// Input: head = []
	// Output: []
	want := []int{}
	if got := toSlice(sortList(fromSlice([]int{}))); !equalInts(got, want) {
		t.Fatalf("sortList([]) = %v, want %v", got, want)
	}
}
