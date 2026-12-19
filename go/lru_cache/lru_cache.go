// 146. LRU Cache
// https://leetcode.com/problems/lru-cache/

package lru_cache

type LRUCache struct {
	c cache
}

func Constructor(capacity int) LRUCache {
	return LRUCache{
		c: newCache(capacity),
	}
}

func (this *LRUCache) Get(key int) int {
	v, ok := this.c.get(uint16(key))
	if !ok {
		return -1
	}
	return int(v)
}

func (this *LRUCache) Put(key int, value int) {
	this.c.put(uint16(key), uint32(value))
}

type node struct {
	prev *node
	next *node
	v    uint32
	k    uint16
}

func (n *node) detach() {
	n.prev.next = n.next
	n.next.prev = n.prev
}

func (n *node) insertAfter(e *node) {
	next := n.next
	e.prev = n
	e.next = next
	n.next = e
	next.prev = e
}

type cache struct {
	nodeMap map[uint16]*node
	ageList *node
	cap     int
	size    int
}

func newCache(cap int) cache {
	if cap < 1 || cap > 3000 {
		panic("bad cap")
	}

	sentinel := &node{}
	sentinel.prev = sentinel
	sentinel.next = sentinel

	return cache{
		nodeMap: make(map[uint16]*node, cap),
		ageList: sentinel,
		cap:     cap,
		size:    0,
	}
}

func (c *cache) get(k uint16) (uint32, bool) {
	n, ok := c.nodeMap[k]
	if !ok {
		return 0, false
	}

	n.detach()
	c.ageList.insertAfter(n)

	return n.v, true
}

func (c *cache) put(k uint16, v uint32) {
	n, ok := c.nodeMap[k]
	if ok {
		n.v = v
		n.detach()
		c.ageList.insertAfter(n)
		return
	}

	if c.size == c.cap {
		// Evict one.
		evicted := c.ageList.prev
		evicted.detach()
		delete(c.nodeMap, evicted.k)
		c.size--
	}

	n = &node{
		v: v,
		k: k,
	}
	c.nodeMap[k] = n
	c.ageList.insertAfter(n)
	c.size++
}
