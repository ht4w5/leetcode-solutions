//! 208. Implement Trie (Prefix Tree)
//! <https://leetcode.com/problems/implement-trie-prefix-tree/>

struct Trie {
    root: Node,
}

impl Trie {
    fn new() -> Self {
        Trie { root: Node::new() }
    }

    fn insert(&mut self, word: String) {
        let mut ptr = &mut self.root;

        for ch in word.bytes() {
            let idx = Self::ch_idx(ch);
            let child = ptr.child[idx].get_or_insert(Box::new(Node::new()));
            ptr = child;
        }

        ptr.valid = true;
    }

    fn search(&self, word: String) -> bool {
        let mut ptr = &self.root;

        for ch in word.bytes() {
            let idx = Self::ch_idx(ch);
            let Some(child) = &ptr.child[idx] else {
                return false;
            };
            ptr = child;
        }

        ptr.valid
    }

    fn starts_with(&self, prefix: String) -> bool {
        let mut ptr = &self.root;

        for ch in prefix.bytes() {
            let idx = Self::ch_idx(ch);
            let Some(child) = &ptr.child[idx] else {
                return false;
            };
            ptr = child;
        }

        true
    }

    fn ch_idx(ch: u8) -> usize {
        (ch - b'a') as usize
    }
}

struct Node {
    child: [Option<Box<Node>>; 26],
    valid: bool,
}

impl Node {
    fn new() -> Self {
        Node {
            child: [const { None }; 26],
            valid: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        // Input
        // ["Trie", "insert", "search", "search", "startsWith", "insert", "search"]
        // [[], ["apple"], ["apple"], ["app"], ["app"], ["app"], ["app"]]
        // Output
        // [null, null, true, false, true, null, true]
        let mut trie = Trie::new();
        trie.insert("apple".to_string());
        assert_eq!(trie.search("apple".to_string()), true);
        assert_eq!(trie.search("app".to_string()), false);
        assert_eq!(trie.starts_with("app".to_string()), true);
        trie.insert("app".to_string());
        assert_eq!(trie.search("app".to_string()), true);
    }
}
