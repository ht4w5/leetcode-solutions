package lru_cache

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
	// ["LRUCache", "put", "put", "get", "put", "get", "put", "get", "get", "get"]
	// [[2], [1, 1], [2, 2], [1], [3, 3], [2], [4, 4], [1], [3], [4]]
	// Output
	// [null, null, null, 1, null, -1, null, -1, 3, 4]
	cache := Constructor(2)
	cache.Put(1, 1)
	cache.Put(2, 2)
	if got := cache.Get(1); got != 1 {
		t.Fatalf("Get(1) = %d, want 1", got)
	}
	cache.Put(3, 3)
	if got := cache.Get(2); got != -1 {
		t.Fatalf("Get(2) = %d, want -1", got)
	}
	cache.Put(4, 4)
	if got := cache.Get(1); got != -1 {
		t.Fatalf("Get(1) = %d, want -1", got)
	}
	if got := cache.Get(3); got != 3 {
		t.Fatalf("Get(3) = %d, want 3", got)
	}
	if got := cache.Get(4); got != 4 {
		t.Fatalf("Get(4) = %d, want 4", got)
	}
}
