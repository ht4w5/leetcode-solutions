// 101. Symmetric Tree
// https://leetcode.com/problems/symmetric-tree/

package symmetric_tree

import (
	"encoding/binary"
	"hash"
	"hash/maphash"
)

type TreeNode struct {
	Val   int
	Left  *TreeNode
	Right *TreeNode
}

func isSymmetric(root *TreeNode) bool {
	var h maphash.Hash
	return hashTree(&h, root.Left, false) == hashTree(&h, root.Right, true)
}

func hashTree(h hash.Hash64, root *TreeNode, revert bool) uint64 {
	var stack []frame
	var buf [8]byte

	stack = append(stack, frame{
		node:      root,
		lastState: stateInit,
	})

	var ret uint64
	for len(stack) > 0 {
		top := &stack[len(stack)-1]
		if top.node == nil {
			h.Reset()
			ret = h.Sum64()
			stack = stack[:len(stack)-1]
			continue
		}

		switch top.lastState {
		case stateInit:
			top.lastState = stateLeft
			stack = append(stack, frame{
				node:      top.node.Left,
				lastState: stateInit,
			})
			continue
		case stateLeft:
			top.lastState = stateRight
			top.leftHash = ret
			stack = append(stack, frame{
				node:      top.node.Right,
				lastState: stateInit,
			})
			continue
		case stateRight:
			h.Reset()
			binary.NativeEndian.PutUint64(buf[:], uint64(top.node.Val))
			h.Write(buf[:])
			if revert {
				binary.NativeEndian.PutUint64(buf[:], ret)
				h.Write(buf[:])
				binary.NativeEndian.PutUint64(buf[:], top.leftHash)
				h.Write(buf[:])
			} else {
				binary.NativeEndian.PutUint64(buf[:], top.leftHash)
				h.Write(buf[:])
				binary.NativeEndian.PutUint64(buf[:], ret)
				h.Write(buf[:])
			}
			ret = h.Sum64()
			stack = stack[:len(stack)-1]
			continue
		}
	}

	return ret
}

type frame struct {
	node      *TreeNode
	leftHash  uint64
	lastState state
}

type state uint8

const (
	stateInit state = iota
	stateLeft
	stateRight
)
