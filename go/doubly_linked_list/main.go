package main

import "fmt"

type Node struct {
	Value int
	Prev  *Node
	Next  *Node
}

type DoublyLinkedList struct {
	head *Node // sentinel
	tail *Node // sentinel
	size int
}

func NewDoublyLinkedList() *DoublyLinkedList {
	head := &Node{}
	tail := &Node{}
	head.Next = tail
	tail.Prev = head

	return &DoublyLinkedList{
		head: head,
		tail: tail,
		size: 0,
	}
}

func (l *DoublyLinkedList) insertAfter(node *Node, value int) *Node {
	newNode := &Node{
		Value: value,
		Prev:  node,
		Next:  node.Next,
	}
	node.Next.Prev = newNode
	node.Next = newNode
	l.size++
	return newNode
}

func (l *DoublyLinkedList) InsertAtHead(value int) *Node {
	return l.insertAfter(l.head, value)
}

func (l *DoublyLinkedList) InsertAtTail(value int) *Node {
	return l.insertAfter(l.tail.Prev, value)
}

func (l *DoublyLinkedList) RemoveNode(node *Node) {
	if node == l.head || node == l.tail {
		return
	}
	node.Prev.Next = node.Next
	node.Next.Prev = node.Prev
	l.size--
}

func (l *DoublyLinkedList) RemoveHead() (int, bool) {
	if l.size == 0 {
		return 0, false
	}
	value := l.head.Next.Value
	l.RemoveNode(l.head.Next)
	return value, true
}

func (l *DoublyLinkedList) RemoveTail() (int, bool) {
	if l.size == 0 {
		return 0, false
	}
	value := l.tail.Prev.Value
	l.RemoveNode(l.tail.Prev)
	return value, true
}

// moves a node to the tail — used by LRU caches to mark "most recently used."
func (l *DoublyLinkedList) MoveToTail(node *Node) {
	if node == l.head || node == l.tail || node == l.tail.Prev {
		return
	}
	// reuse the primitives we already built
	l.RemoveNode(node)
	node.Prev = l.tail.Prev
	node.Next = l.tail
	l.tail.Prev.Next = node
	l.tail.Prev = node
	l.size++ // RemoveNode decremented, but we are moving, not removing
}

func (l *DoublyLinkedList) Size() int {
	return l.size
}

func (l *DoublyLinkedList) String() string {
	if l.size == 0 {
		return "[]"
	}

	result := "["
	current := l.head.Next
	for current != l.tail {
		result += fmt.Sprintf("%d", current.Value)
		if current.Next != l.tail {
			result += " <-> "
		}
		current = current.Next
	}
	return result + "]"
}

// --- LRU Cache ---

type LRUCache struct {
	capacity int
	cache    map[int]*CacheNode
	list     *DoublyLinkedList
}

type CacheNode struct {
	key   int
	value int
	node  *Node
}

func NewLRUCache(capacity int) *LRUCache {
	return &LRUCache{
		capacity: capacity,
		cache:    make(map[int]*CacheNode),
		list:     NewDoublyLinkedList(),
	}
}

func (c *LRUCache) Get(key int) (int, bool) {
	entry, exists := c.cache[key]
	if !exists {
		return 0, false
	}

	// move to most recently used position
	c.list.MoveToTail(entry.node)
	return entry.value, true
}

func (c *LRUCache) Put(key int, value int) {
	if entry, exists := c.cache[key]; exists {
		// update existing entry
		entry.value = value
		c.list.MoveToTail(entry.node)
		return
	}

	// evict if at capacity
	if c.list.Size() >= c.capacity {
		// remove least recently used (head)
		lruNode := c.list.head.Next
		lruKey := lruNode.Value
		c.list.RemoveNode(lruNode)
		delete(c.cache, lruKey)
	}

	// the list node stores the key (not the value) so that during eviction
	// we can look up and delete the corresponding hash map entry
	node := c.list.InsertAtTail(key)
	c.cache[key] = &CacheNode{
		key:   key,
		value: value,
		node:  node,
	}
}

func main() {
	list := NewDoublyLinkedList()

	list.InsertAtTail(10)
	list.InsertAtTail(20)
	list.InsertAtTail(30)
	fmt.Println(list) // [10 <-> 20 <-> 30]

	list.InsertAtHead(5)
	fmt.Println(list) // [5 <-> 10 <-> 20 <-> 30]

	// get reference to node with 20
	node := list.head.Next.Next.Next // 20
	list.RemoveNode(node)
	fmt.Println(list) // [5 <-> 10 <-> 30]

	// remove from both ends
	list.RemoveHead()
	fmt.Println(list) // [10 <-> 30]

	list.RemoveTail()
	fmt.Println(list) // [10]

	// LRU cache demo — capacity 3, matches the sequence in the lesson
	fmt.Println()
	lru := NewLRUCache(3)
	lru.Put(1, 100)
	lru.Put(2, 200)
	lru.Put(3, 300)

	if v, ok := lru.Get(1); ok {
		fmt.Printf("Get(1) = %d\n", v) // moves 1 to MRU; order becomes [2, 3, 1]
	}

	lru.Put(4, 400) // evicts key 2 (LRU); order becomes [3, 1, 4]

	if _, ok := lru.Get(2); !ok {
		fmt.Println("Get(2) = miss (evicted)")
	}
	if v, ok := lru.Get(3); ok {
		fmt.Printf("Get(3) = %d\n", v)
	}
	if v, ok := lru.Get(4); ok {
		fmt.Printf("Get(4) = %d\n", v)
	}
}
