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
	this.root.insert([]byte(word))
}

func (this *Trie) Search(word string) bool {
	return this.root.search([]byte(word))
}

func (this *Trie) StartsWith(prefix string) bool {
	return this.root.startsWith([]byte(prefix))
}

type node struct {
	child [26]*node
	valid bool
}

func (n *node) startsWith(prefix []byte) bool {
	if n == nil {
		return false
	}

	if len(prefix) == 0 {
		return true
	}

	return n.child[chIdx(prefix[0])].startsWith(prefix[1:])
}

func (n *node) search(word []byte) bool {
	if n == nil {
		return false
	}
	if len(word) == 0 {
		return n.valid
	}

	return n.child[chIdx(word[0])].search(word[1:])
}

func (n *node) insert(word []byte) {
	if len(word) == 0 {
		n.valid = true
		return
	}

	idx := chIdx(word[0])

	child := n.child[idx]
	if child == nil {
		child = &node{}
		n.child[idx] = child
	}

	child.insert(word[1:])
}

func chIdx(ch byte) int {
	return int(ch - 'a')
}
