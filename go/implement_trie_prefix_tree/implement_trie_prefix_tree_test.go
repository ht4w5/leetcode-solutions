package implement_trie_prefix_tree

import "testing"

func recoverFail(t *testing.T) {
	t.Helper()
	if r := recover(); r != nil {
		t.Fatal(r)
	}
}

func TestExample1(t *testing.T) {
	defer recoverFail(t)
	// Input
	// ["Trie", "insert", "search", "search", "startsWith", "insert", "search"]
	// [[], ["apple"], ["apple"], ["app"], ["app"], ["app"], ["app"]]
	// Output
	// [null, null, true, false, true, null, true]
	trie := Constructor()
	trie.Insert("apple")
	if got := trie.Search("apple"); got != true {
		t.Fatalf("Search(\"apple\") = %v, want true", got)
	}
	if got := trie.Search("app"); got != false {
		t.Fatalf("Search(\"app\") = %v, want false", got)
	}
	if got := trie.StartsWith("app"); got != true {
		t.Fatalf("StartsWith(\"app\") = %v, want true", got)
	}
	trie.Insert("app")
	if got := trie.Search("app"); got != true {
		t.Fatalf("Search(\"app\") = %v, want true", got)
	}
}
