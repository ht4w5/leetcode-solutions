// 160. Intersection of Two Linked Lists
// https://leetcode.com/problems/intersection-of-two-linked-lists/

package intersection_of_two_linked_lists

// ListNode is the definition for a singly-linked list, as LeetCode declares it.
type ListNode struct {
	Val  int
	Next *ListNode
}

func getIntersectionNode(headA, headB *ListNode) *ListNode {
	aLen, bLen := findLen(headA), findLen(headB)

	var headLong, headShort *ListNode
	delta := 0
	if aLen > bLen {
		headLong = headA
		headShort = headB
		delta = aLen - bLen
	} else {
		headLong = headB
		headShort = headA
		delta = bLen - aLen
	}

	for range delta {
		headLong = headLong.Next
	}

	for {
		if headLong == headShort {
			return headLong
		}
		headLong = headLong.Next
		headShort = headShort.Next
	}
}

func findLen(head *ListNode) int {
	l := 0
	for head != nil {
		head = head.Next
		l++
	}
	return l
}
