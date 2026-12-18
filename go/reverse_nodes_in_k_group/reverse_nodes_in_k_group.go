// 25. Reverse Nodes in k-Group
// https://leetcode.com/problems/reverse-nodes-in-k-group/

package reverse_nodes_in_k_group

type ListNode struct {
	Val  int
	Next *ListNode
}

func reverseKGroup(head *ListNode, k int) *ListNode {
	sentinel := &ListNode{Next: head}

	pfx := sentinel
	for {
		last, ok := reverse(pfx, k)
		if !ok {
			break
		}
		pfx = last
	}

	return sentinel.Next
}

func reverse(pfx *ListNode, k int) (last *ListNode, ok bool) {
	// Validate k-group.
	ptr := pfx
	for range k {
		ptr = ptr.Next
		if ptr == nil {
			return
		}
	}
	end := ptr
	sfx := ptr.Next

	ptr = pfx.Next
	prev := pfx
	for ptr != sfx {
		next := ptr.Next
		ptr.Next = prev
		prev = ptr
		ptr = next
	}

	pfx.Next.Next = sfx
	last = pfx.Next
	pfx.Next = end
	ok = true
	return
}
