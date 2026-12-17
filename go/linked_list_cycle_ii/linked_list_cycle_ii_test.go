package linked_list_cycle_ii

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
	tail.Next = nodeAt(head, pos)
	return head
}

// nodeAt returns the node at index idx (0-indexed).
func nodeAt(head *ListNode, idx int) *ListNode {
	for i := 0; i < idx; i++ {
		head = head.Next
	}
	return head
}

func TestExample1(t *testing.T) {
	defer recoverFail(t)
	// Input: head = [3,2,0,-4], pos = 1
	// Output: tail connects to node index 1
	head := fromSliceWithCycle([]int{3, 2, 0, -4}, 1)
	want := nodeAt(head, 1)
	if got := detectCycle(head); got != want {
		t.Fatalf("detectCycle([3,2,0,-4], pos = 1) = %p, want node at index 1 (%p)", got, want)
	}
}

func TestExample2(t *testing.T) {
	defer recoverFail(t)
	// Input: head = [1,2], pos = 0
	// Output: tail connects to node index 0
	head := fromSliceWithCycle([]int{1, 2}, 0)
	want := nodeAt(head, 0)
	if got := detectCycle(head); got != want {
		t.Fatalf("detectCycle([1,2], pos = 0) = %p, want node at index 0 (%p)", got, want)
	}
}

func TestExample3(t *testing.T) {
	defer recoverFail(t)
	// Input: head = [1], pos = -1
	// Output: no cycle
	if got := detectCycle(fromSliceWithCycle([]int{1}, -1)); got != nil {
		t.Fatalf("detectCycle([1], pos = -1) = %p, want no cycle (nil)", got)
	}
}
