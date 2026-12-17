// 142. Linked List Cycle II
// https://leetcode.com/problems/linked-list-cycle-ii/

package linked_list_cycle_ii

type ListNode struct {
	Val  int
	Next *ListNode
}

func detectCycle(head *ListNode) *ListNode {
	fast := head
	slow := head

	loopAndHeadLen := 0
	for {
		loopAndHeadLen++
		if fast == nil {
			return nil
		}
		fast = fast.Next
		if fast == nil {
			return nil
		}
		fast = fast.Next
		if slow == nil {
			return nil
		}
		slow = slow.Next
		if fast == slow {
			break
		}
	}

	ptr := head
	for {
		if ptr == fast {
			return ptr
		}
		ptr = ptr.Next
		fast = fast.Next
	}
}
