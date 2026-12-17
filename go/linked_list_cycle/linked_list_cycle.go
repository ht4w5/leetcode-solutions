// 141. Linked List Cycle
// https://leetcode.com/problems/linked-list-cycle/

package linked_list_cycle

type ListNode struct {
	Val  int
	Next *ListNode
}

func hasCycle(head *ListNode) bool {
	fast := head
	slow := head

	for {
		if fast == nil {
			return false
		}
		fast = fast.Next
		if fast == nil {
			return false
		}
		fast = fast.Next
		if slow == nil {
			return false
		}
		slow = slow.Next
		if fast == slow {
			return true
		}
	}
}
