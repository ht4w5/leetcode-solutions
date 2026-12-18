// 19. Remove Nth Node From End of List
// https://leetcode.com/problems/remove-nth-node-from-end-of-list/

package remove_nth_node_from_end_of_list

type ListNode struct {
	Val  int
	Next *ListNode
}

func removeNthFromEnd(head *ListNode, n int) *ListNode {
	sentinal := &ListNode{Next: head}
	first, second := head, sentinal
	for range n {
		first = first.Next
	}

	for {
		if first == nil {
			break
		}
		first = first.Next
		second = second.Next
	}

	second.Next = second.Next.Next

	return sentinal.Next
}
