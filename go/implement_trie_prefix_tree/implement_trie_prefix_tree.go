// 208. Implement Trie (Prefix Tree)
// https://leetcode.com/problems/implement-trie-prefix-tree/

package implement_trie_prefix_tree

type Trie struct {
	root *node
}

func Constructor() Trie {
	return Trie{
		&node{},
	}
}

func (this *Trie) Insert(word string) {
	ptr := this.root

	for _, ch := range word {
		idx := chIdx(ch)
		child := ptr.child[idx]
		if child == nil {
			child = &node{}
			ptr.child[idx] = child
		}
		ptr = child
	}

	ptr.valid = true
}

func (this *Trie) Search(word string) bool {
	ptr := this.root

	for _, ch := range word {
		idx := chIdx(ch)
		child := ptr.child[idx]
		if child == nil {
			return false
		}
		ptr = child
	}

	return ptr.valid
}

func (this *Trie) StartsWith(prefix string) bool {
	ptr := this.root

	for _, ch := range prefix {
		idx := chIdx(ch)
		child := ptr.child[idx]
		if child == nil {
			return false
		}
		ptr = child
	}

	return true
}

type node struct {
	child [26]*node
	valid bool
}

func chIdx(ch rune) int {
	return int(ch - 'a')
}
