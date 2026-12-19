// 148. Sort List
// https://leetcode.com/problems/sort-list/

package sort_list

type ListNode struct {
	Val  int
	Next *ListNode
}

func sortList(head *ListNode) *ListNode {
	if head == nil || head.Next == nil {
		return head
	}

	len := 0
	for ptr := head; ptr != nil; ptr = ptr.Next {
		len++
	}

	sentinel := &ListNode{Next: head}

	for w := 1; w < len; w *= 2 {
		tail := sentinel
		ptr := sentinel.Next

		for ptr != nil {
			left := ptr
			right := split(left, w)
			ptr = split(right, w)
			tail = merge(left, right, tail)
		}
	}

	return sentinel.Next
}

func split(head *ListNode, len int) *ListNode {
	for range len - 1 {
		if head == nil {
			return nil
		}
		head = head.Next
	}
	if head == nil {
		return nil
	}
	rest := head.Next
	head.Next = nil
	return rest
}

func merge(a, b, tail *ListNode) *ListNode {
	for a != nil && b != nil {
		if a.Val <= b.Val {
			tail.Next = a
			a = a.Next
		} else {
			tail.Next = b
			b = b.Next
		}
		tail = tail.Next
	}

	if a != nil {
		tail.Next = a
	} else {
		tail.Next = b
	}

	for tail.Next != nil {
		tail = tail.Next
	}

	return tail
}
