// 24. Swap Nodes in Pairs
// https://leetcode.com/problems/swap-nodes-in-pairs/

package swap_nodes_in_pairs

type ListNode struct {
	Val  int
	Next *ListNode
}

func swapPairs(head *ListNode) *ListNode {
	sentinel := &ListNode{Next: head}

	ptr := sentinel
	for {
		first := ptr.Next
		if first == nil {
			break
		}
		second := first.Next
		if second == nil {
			break
		}
		third := second.Next

		// Swap.
		ptr.Next = second
		first.Next = third
		second.Next = first

		// Advance.
		ptr = first
	}

	return sentinel.Next
}
