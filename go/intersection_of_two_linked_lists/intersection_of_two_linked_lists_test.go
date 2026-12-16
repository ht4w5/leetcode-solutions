package intersection_of_two_linked_lists

import "testing"

// recoverFail turns the scaffold's panic("not yet implemented") into a per-test
// failure, so every example reports red instead of aborting the test binary.
func recoverFail(t *testing.T) {
	t.Helper()
	if r := recover(); r != nil {
		t.Fatal(r)
	}
}

// fromSlice builds the linked list vals[0] -> vals[1] -> ... -> nil.
func fromSlice(vals []int) *ListNode {
	return fromSliceWithTail(vals, nil)
}

// fromSliceWithTail builds the linked list vals[0] -> ... -> tail, reusing the
// tail node itself so two lists can share it (the custom judge's structure).
func fromSliceWithTail(vals []int, tail *ListNode) *ListNode {
	head := tail
	for i := len(vals) - 1; i >= 0; i-- {
		head = &ListNode{Val: vals[i], Next: head}
	}
	return head
}

func TestExample1(t *testing.T) {
	defer recoverFail(t)
	// Input: intersectVal = 8, listA = [4,1,8,4,5], listB = [5,6,1,8,4,5], skipA = 2, skipB = 3
	// Output: Intersected at '8'
	shared := fromSlice([]int{8, 4, 5}) // listA[skipA:] == listB[skipB:]
	headA := fromSliceWithTail([]int{4, 1}, shared)
	headB := fromSliceWithTail([]int{5, 6, 1}, shared)
	if got := getIntersectionNode(headA, headB); got != shared {
		t.Fatalf("getIntersectionNode = %v, want the shared node at '8'", got)
	}
}

func TestExample2(t *testing.T) {
	defer recoverFail(t)
	// Input: intersectVal = 2, listA = [1,9,1,2,4], listB = [3,2,4], skipA = 3, skipB = 1
	// Output: Intersected at '2'
	shared := fromSlice([]int{2, 4}) // listA[skipA:] == listB[skipB:]
	headA := fromSliceWithTail([]int{1, 9, 1}, shared)
	headB := fromSliceWithTail([]int{3}, shared)
	if got := getIntersectionNode(headA, headB); got != shared {
		t.Fatalf("getIntersectionNode = %v, want the shared node at '2'", got)
	}
}

func TestExample3(t *testing.T) {
	defer recoverFail(t)
	// Input: intersectVal = 0, listA = [2,6,4], listB = [1,5], skipA = 3, skipB = 2
	// Output: No intersection
	headA := fromSlice([]int{2, 6, 4})
	headB := fromSlice([]int{1, 5})
	if got := getIntersectionNode(headA, headB); got != nil {
		t.Fatalf("getIntersectionNode = %v, want nil (no intersection)", got)
	}
}
