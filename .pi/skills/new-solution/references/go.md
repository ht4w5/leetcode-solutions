# Go scaffold

The fallback when LeetCode ships no `rust` code snippet for the problem: take the `golang` snippet instead and scaffold in Go. Same red rule — the body is `panic("not yet implemented")` and every example test fails only with that. This file restates steps 2–5 for Go.

## Layout

Each problem is its own package: `go/{slug}/{slug}.go` plus `go/{slug}/{slug}_test.go`, package `{slug}` — `slug` is the URL's last path segment with `-` written `_` (the snake_case title when the exercise was pasted). `go/go.mod` sits at `go/`; create it when missing:

```go
module leetcode

go 1.27
```

When the package directory already exists, report it and stop — the problem is already scaffolded.

## The file

The signature is verbatim the `golang` snippet, LeetCode's Go naming and all; `ListNode` / `TreeNode` are the structs the snippet declares at the top. The doc comment matches the number and title; the URL is always `https://leetcode.com/problems/{slug}/`.

```go
// 160. Intersection of Two Linked Lists
// https://leetcode.com/problems/intersection-of-two-linked-lists/

package intersection_of_two_linked_lists

type ListNode struct {
	Val  int
	Next *ListNode
}

func getIntersectionNode(headA, headB *ListNode) *ListNode {
	panic("not yet implemented")
}
```

## The tests

One `TestExampleN` per example, named after its number in the paste, with the original `Input:`/`Output:` lines kept as comments directly above the assertion. A Go panic aborts the whole test binary, so every test opens with `defer recoverFail(t)`, which turns the stub's panic into a per-test failure and keeps each example red on its own:

```go
func recoverFail(t *testing.T) {
	t.Helper()
	if r := recover(); r != nil {
		t.Fatal(r)
	}
}
```

Builders inside the test file — the Go edition of [`helpers.md`](helpers.md)'s list builders:

```go
func fromSlice(vals []int) *ListNode {
	return fromSliceWithTail(vals, nil)
}

func fromSliceWithTail(vals []int, tail *ListNode) *ListNode {
	head := tail
	for i := len(vals) - 1; i >= 0; i-- {
		head = &ListNode{Val: vals[i], Next: head}
	}
	return head
}
```

`fromSliceWithTail` reuses the tail node so two lists can share it (LeetCode's intersection judge). Pointer-shaped returns compare by identity: assert the exact node the judge would accept, not just its value. Tree problems: translate the builders in [`helpers.md`](helpers.md) to Go the same way.

An empty slice expected output (`[]`) must accept either `nil` or an empty slice — LeetCode accepts both, and `reflect.DeepEqual([]int(nil), []int{})` is false. Assert `len(got) == 0` instead, with a comment above the assertion:

```go
// Input: root = []
// Output: []
root := fromLevelOrder([]*int{})
// empty output accepts nil or []int{}
if got := inorderTraversal(root); len(got) != 0 {
	t.Fatalf("inorderTraversal([]) = %v, want []", got)
}
```

When an example needs more than a plain list or tree — LeetCode's `pos` on cycle problems, a shared tail — add a problem-specific builder in the test file, e.g. `fromSliceWithCycle(vals []int, pos int) *ListNode` for cycle problems. A complete test in the repo's assertion idiom:

```go
func TestExample1(t *testing.T) {
	defer recoverFail(t)
	// Input: head = [3,2,0,-4], pos = 1
	// Output: true
	if got := hasCycle(fromSliceWithCycle([]int{3, 2, 0, -4}, 1)); got != true {
		t.Fatalf("hasCycle([3,2,0,-4], pos = 1) = %v, want true", got)
	}
}
```

## Literal translation

| LeetCode | Go value | Go type |
|---|---|---|
| `[1,2,3]` | `[]int{1, 2, 3}` | `[]int` |
| `[[1,2],[3,4]]` | `[][]int{{1, 2}, {3, 4}}` | `[][]int` |
| `"ab"` | `"ab"` | `string` |
| `null` | `nil` | `*ListNode` / `*TreeNode` |
| `true` / `3` / `'a'` | `true` / `3` / `'a'` | `bool` / `int` / `rune` |

For a "Design a ..." problem the skeleton is the type and its methods, on pointer receivers where mutation is implied; one test per example walks its operation sequence, asserting each return value in order.

## Verify and commit

In `go/`: `gofmt -l .` and `go vet ./...` come back clean, and `go test ./...` compiles and each example fails only with `not yet implemented`. Fix translation mistakes until that is the case; the expected outputs stay exactly as pasted. Commit the package directory as `chore: add {slug}` — there is no module wiring beyond `go.mod`.
