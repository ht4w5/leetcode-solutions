package linked_list_cycle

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

// fromSliceWithCycle builds vals and links the tail to the node at index pos
// (LeetCode's `pos`); pos == -1 leaves the list acyclic.
func fromSliceWithCycle(vals []int, pos int) *ListNode {
	head := fromSlice(vals)
	if pos < 0 {
		return head
	}
	tail := head
	for tail.Next != nil {
		tail = tail.Next
	}
	cycle := head
	for i := 0; i < pos; i++ {
		cycle = cycle.Next
	}
	tail.Next = cycle
	return head
}

func TestExample1(t *testing.T) {
	defer recoverFail(t)
	// Input: head = [3,2,0,-4], pos = 1
	// Output: true
	if got := hasCycle(fromSliceWithCycle([]int{3, 2, 0, -4}, 1)); got != true {
		t.Fatalf("hasCycle([3,2,0,-4], pos = 1) = %v, want true", got)
	}
}

func TestExample2(t *testing.T) {
	defer recoverFail(t)
	// Input: head = [1,2], pos = 0
	// Output: true
	if got := hasCycle(fromSliceWithCycle([]int{1, 2}, 0)); got != true {
		t.Fatalf("hasCycle([1,2], pos = 0) = %v, want true", got)
	}
}

func TestExample3(t *testing.T) {
	defer recoverFail(t)
	// Input: head = [1], pos = -1
	// Output: false
	if got := hasCycle(fromSliceWithCycle([]int{1}, -1)); got != false {
		t.Fatalf("hasCycle([1], pos = -1) = %v, want false", got)
	}
}
