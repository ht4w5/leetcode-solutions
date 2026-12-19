// 23. Merge k Sorted Lists
// https://leetcode.com/problems/merge-k-sorted-lists/

package merge_k_sorted_lists

type ListNode struct {
	Val  int
	Next *ListNode
}

func mergeKLists(lists []*ListNode) *ListNode {
	if len(lists) == 0 {
		return nil
	}
	unmerged := lists
	merged := lists[:0]
	for {
		for len(unmerged) >= 2 {
			sentinel := &ListNode{}
			mergeAndAppend(sentinel, unmerged[0], unmerged[1])
			merged = append(merged, sentinel.Next)
			unmerged = unmerged[2:]
		}
		merged = append(merged, unmerged...)

		if len(merged) == 1 {
			break
		}

		unmerged = merged
		merged = merged[:0]
	}

	return merged[0]
}

func mergeAndAppend(tail, a, b *ListNode) {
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
}
