---
name: new-solution
description: Scaffold a LeetCode solution skeleton with one failing test per example: Rust by default, Go when LeetCode has no Rust snippet for the problem. Given a pasted exercise or a leetcode.com / leetcode.cn URL. Use when the user pastes a LeetCode exercise, shares a LeetCode problem link, or asks to start a new problem in this repo.
---

# New solution scaffold

From a pasted LeetCode exercise produce a compile-ready skeleton: the problem's function under `impl Solution` with a `todo!()` body, and one test per example built from the pasted input/output. The result is **red** — every test fails only with `not yet implemented`. Solving is a separate task; leave the body at `todo!()`.

## Steps

1. **Get the exercise.** A pasted exercise is ready as-is. From a problem URL, fetch from leetcode.com's GraphQL endpoint — a leetcode.cn link names the same slug there:

   ```bash
   slug="two-sum"  # the URL's last path segment
   curl -sS "https://leetcode.com/graphql/" -H 'Content-Type: application/json' --data-raw \
     "{\"query\":\"{ question(titleSlug: \\\"$slug\\\") { questionFrontendId title content codeSnippets { langSlug code } sampleTestCase } }\"}"
   ```

   From the JSON take `questionFrontendId` (number), `title`, the `rust` entry of `codeSnippets` (the exact signature), and the examples out of the `content` HTML. Some problems ship no `rust` snippet at all — for those, take the `golang` entry and scaffold in Go per [`references/go.md`](references/go.md), which restates steps 2–5. If the fetch fails, ask the user to paste the exercise.
   Done when the number, title, signature, and every example's input values and output value are in hand.

2. **Create `src/{slug}.rs`.** `slug` is the URL's last path segment with `-` written `_` (the snake_case title when the exercise was pasted). When the file already exists, report it and stop — the problem is already scaffolded:

   ```rust
   //! 1. Two Sum
   //! <https://leetcode.com/problems/two-sum/>

   struct Solution;

   impl Solution {
       pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
           todo!()
       }
   }

   #[cfg(test)]
   mod tests {
       use super::*;

       #[test]
       fn example_1() {
           // Input: nums = [2,7,11,15], target = 9
           // Output: [0,1]
           assert_eq!(Solution::two_sum(vec![2, 7, 11, 15], 9), vec![0, 1]);
       }
   }
   ```

   - One `example_N` test per example in the paste, named after its number there, with the original `Input:`/`Output:` lines kept as comments directly above the assertion.
   - The signature stays exactly as LeetCode states it; the body is `todo!()`.
   - Match the doc comment to the number and title; the URL is always `https://leetcode.com/problems/{slug}/`.

3. **Wire the module.** Add `mod {slug};` to `src/lib.rs`, creating the file when missing, keeping the list sorted by module name.

4. **Verify red.** `cargo test {slug}` compiles, and each example fails only with `not yet implemented`. Fix translation mistakes until that is the case; the expected outputs stay exactly as pasted. Unused-parameter warnings are expected before the solution is written.

5. **Commit.** Commit `src/{slug}.rs` and the `src/lib.rs` wiring as `chore: add {slug}`, matching the repo's scaffold commits.

## Literal translation

| LeetCode | Rust value | Rust type |
|---|---|---|
| `[1,2,3]` | `vec![1, 2, 3]` | `Vec<i32>` |
| `[[1,2],[3,4]]` | `vec![vec![1, 2], vec![3, 4]]` | `Vec<Vec<i32>>` |
| `"ab"` | `"ab".to_string()` | `String` |
| `null` | `None` | `Option<...>` |
| `true` / `3` / `'a'` | `true` / `3` / `'a'` | `bool` / `i32` / `char` |

Type words in a non-Rust signature map as: `int` → `i32`, `long` → `i64`, `double` → `f64`, `bool` → `bool`, `char` → `char`, `string` → `String`, `vector<int>` → `Vec<i32>`, `vector<vector<int>>` → `Vec<Vec<i32>>`, `ListNode` / `TreeNode` → the structs in [`references/helpers.md`](references/helpers.md).

## Non-unique answers

When the problem accepts any of several answers ("in any order", "return any ..."), assert the acceptance criterion rather than one exact output — sort before comparing, or assert membership — and say so in a comment above the assertion: `// any order accepted`.

## Design problems

For a "Design a ..." problem the skeleton is the type and its methods (`&mut self` where mutation is implied). One test per example walks its operation sequence, asserting each return value in order.

## ListNode / TreeNode problems

Use the structs and test builders in [`references/helpers.md`](references/helpers.md); they turn the pasted `[1,2,3]` / `[3,9,20,null,null,15,7]` notation into the trees and lists the tests need.
