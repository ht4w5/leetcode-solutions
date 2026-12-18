// 138. Copy List with Random Pointer
// https://leetcode.com/problems/copy-list-with-random-pointer/

package copy_list_with_random_pointer

type Node struct {
	Val    int
	Next   *Node
	Random *Node
}

func copyRandomList(head *Node) *Node {
	newSentinel := &Node{}

	// Map all nodes to new nodes.
	nodeMap := make(map[*Node]*Node)
	ptr := head
	newPtr := newSentinel

	for ptr != nil {
		newNode := &Node{
			Val:    ptr.Val,
			Next:   nil,
			Random: ptr.Random,
		}
		newPtr.Next = newNode
		nodeMap[ptr] = newNode
		ptr = ptr.Next
		newPtr = newPtr.Next
	}

	newPtr = newSentinel.Next
	for newPtr != nil {
		if newPtr.Random != nil {
			newPtr.Random = nodeMap[newPtr.Random]
		}
		newPtr = newPtr.Next
	}

	return newSentinel.Next
}
