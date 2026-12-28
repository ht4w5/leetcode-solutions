//! 208. Implement Trie (Prefix Tree)
//! <https://leetcode.com/problems/implement-trie-prefix-tree/>

struct Trie;

impl Trie {
    fn new() -> Self {
        todo!()
    }

    fn insert(&mut self, word: String) {
        todo!()
    }

    fn search(&self, word: String) -> bool {
        todo!()
    }

    fn starts_with(&self, prefix: String) -> bool {
        todo!()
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
