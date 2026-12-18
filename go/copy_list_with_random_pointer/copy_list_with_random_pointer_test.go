package copy_list_with_random_pointer

import "testing"

func recoverFail(t *testing.T) {
	t.Helper()
	if r := recover(); r != nil {
		t.Fatal(r)
	}
}

// randomEntry mirrors LeetCode's [val, random_index] notation; random == -1 means null.
type randomEntry struct {
	val    int
	random int
}

func fromRandomEntries(entries []randomEntry) *Node {
	nodes := make([]*Node, len(entries))
	for i, e := range entries {
		nodes[i] = &Node{Val: e.val}
	}
	for i, e := range entries {
		if i+1 < len(nodes) {
			nodes[i].Next = nodes[i+1]
		}
		if e.random >= 0 {
			nodes[i].Random = nodes[e.random]
		}
	}
	if len(nodes) == 0 {
		return nil
	}
	return nodes[0]
}

func toRandomEntries(head *Node) []randomEntry {
	index := map[*Node]int{}
	i := 0
	for n := head; n != nil; n = n.Next {
		index[n] = i
		i++
	}
	out := []randomEntry{}
	for n := head; n != nil; n = n.Next {
		r := -1
		if n.Random != nil {
			r = index[n.Random]
		}
		out = append(out, randomEntry{val: n.Val, random: r})
	}
	return out
}

func equalEntries(a, b []randomEntry) bool {
	if len(a) != len(b) {
		return false
	}
	for i := range a {
		if a[i] != b[i] {
			return false
		}
	}
	return true
}

// isDeepCopy reports whether copy consists of brand-new nodes whose random
// pointers all point into the copied list.
func isDeepCopy(orig, copy *Node) bool {
	origNodes := map[*Node]bool{}
	for n := orig; n != nil; n = n.Next {
		origNodes[n] = true
	}
	copyNodes := map[*Node]bool{}
	for n := copy; n != nil; n = n.Next {
		if origNodes[n] {
			return false
		}
		copyNodes[n] = true
	}
	for n := copy; n != nil; n = n.Next {
		if n.Random != nil && (origNodes[n.Random] || !copyNodes[n.Random]) {
			return false
		}
	}
	return true
}

func TestExample1(t *testing.T) {
	defer recoverFail(t)
	// Input: head = [[7,null],[13,0],[11,4],[10,2],[1,0]]
	// Output: [[7,null],[13,0],[11,4],[10,2],[1,0]]
	input := []randomEntry{{7, -1}, {13, 0}, {11, 4}, {10, 2}, {1, 0}}
	orig := fromRandomEntries(input)
	got := copyRandomList(orig)
	if !isDeepCopy(orig, got) || !equalEntries(toRandomEntries(got), input) {
		t.Fatalf("copyRandomList(%v) = %v, want %v", input, toRandomEntries(got), input)
	}
}

func TestExample2(t *testing.T) {
	defer recoverFail(t)
	// Input: head = [[1,1],[2,1]]
	// Output: [[1,1],[2,1]]
	input := []randomEntry{{1, 1}, {2, 1}}
	orig := fromRandomEntries(input)
	got := copyRandomList(orig)
	if !isDeepCopy(orig, got) || !equalEntries(toRandomEntries(got), input) {
		t.Fatalf("copyRandomList(%v) = %v, want %v", input, toRandomEntries(got), input)
	}
}

func TestExample3(t *testing.T) {
	defer recoverFail(t)
	// Input: head = [[3,null],[3,0],[3,null]]
	// Output: [[3,null],[3,0],[3,null]]
	input := []randomEntry{{3, -1}, {3, 0}, {3, -1}}
	orig := fromRandomEntries(input)
	got := copyRandomList(orig)
	if !isDeepCopy(orig, got) || !equalEntries(toRandomEntries(got), input) {
		t.Fatalf("copyRandomList(%v) = %v, want %v", input, toRandomEntries(got), input)
	}
}
