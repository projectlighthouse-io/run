package main

import "fmt"

// --- TreeSet ---

type node struct {
	value int
	left  *node
	right *node
}

type TreeSet struct {
	root *node
	size int
}

func NewTreeSet() *TreeSet {
	return &TreeSet{}
}

func (s *TreeSet) Add(value int) bool {
	if s.root == nil {
		s.root = &node{value: value}
		s.size++
		return true
	}

	current := s.root
	for {
		if value < current.value {
			if current.left == nil {
				current.left = &node{value: value}
				s.size++
				return true
			}
			current = current.left
		} else if value > current.value {
			if current.right == nil {
				current.right = &node{value: value}
				s.size++
				return true
			}
			current = current.right
		} else {
			return false
		}
	}
}

func (s *TreeSet) Contains(value int) bool {
	current := s.root
	for current != nil {
		if value < current.value {
			current = current.left
		} else if value > current.value {
			current = current.right
		} else {
			return true
		}
	}
	return false
}

func (s *TreeSet) Remove(value int) bool {
	var parent *node
	current := s.root
	isLeftChild := false

	for current != nil && current.value != value {
		parent = current
		if value < current.value {
			current = current.left
			isLeftChild = true
		} else {
			current = current.right
			isLeftChild = false
		}
	}

	if current == nil {
		return false
	}

	if current.left == nil && current.right == nil {
		if current == s.root {
			s.root = nil
		} else if isLeftChild {
			parent.left = nil
		} else {
			parent.right = nil
		}
	} else if current.right == nil {
		if current == s.root {
			s.root = current.left
		} else if isLeftChild {
			parent.left = current.left
		} else {
			parent.right = current.left
		}
	} else if current.left == nil {
		if current == s.root {
			s.root = current.right
		} else if isLeftChild {
			parent.left = current.right
		} else {
			parent.right = current.right
		}
	} else {
		successor := current.right
		successorParent := current

		for successor.left != nil {
			successorParent = successor
			successor = successor.left
		}

		current.value = successor.value

		if successorParent == current {
			current.right = successor.right
		} else {
			successorParent.left = successor.right
		}
	}

	s.size--
	return true
}

func (s *TreeSet) Size() int { return s.size }

func (s *TreeSet) ToSlice() []int {
	result := make([]int, 0, s.size)
	var inorder func(*node)
	inorder = func(n *node) {
		if n == nil {
			return
		}
		inorder(n.left)
		result = append(result, n.value)
		inorder(n.right)
	}
	inorder(s.root)
	return result
}

// --- TreeMap ---

type entry struct {
	key   string
	value int
}

type mapNode struct {
	entry entry
	left  *mapNode
	right *mapNode
}

type TreeMap struct {
	root *mapNode
	size int
}

func NewTreeMap() *TreeMap { return &TreeMap{} }

func (m *TreeMap) Put(key string, value int) {
	if m.root == nil {
		m.root = &mapNode{entry: entry{key: key, value: value}}
		m.size++
		return
	}

	current := m.root
	for {
		if key < current.entry.key {
			if current.left == nil {
				current.left = &mapNode{entry: entry{key: key, value: value}}
				m.size++
				return
			}
			current = current.left
		} else if key > current.entry.key {
			if current.right == nil {
				current.right = &mapNode{entry: entry{key: key, value: value}}
				m.size++
				return
			}
			current = current.right
		} else {
			current.entry.value = value
			return
		}
	}
}

func (m *TreeMap) Get(key string) (int, bool) {
	current := m.root
	for current != nil {
		if key < current.entry.key {
			current = current.left
		} else if key > current.entry.key {
			current = current.right
		} else {
			return current.entry.value, true
		}
	}
	return 0, false
}

func (m *TreeMap) Keys() []string {
	result := make([]string, 0, m.size)
	var inorder func(*mapNode)
	inorder = func(n *mapNode) {
		if n == nil {
			return
		}
		inorder(n.left)
		result = append(result, n.entry.key)
		inorder(n.right)
	}
	inorder(m.root)
	return result
}

func (m *TreeMap) Entries() []entry {
	result := make([]entry, 0, m.size)
	var inorder func(*mapNode)
	inorder = func(n *mapNode) {
		if n == nil {
			return
		}
		inorder(n.left)
		result = append(result, n.entry)
		inorder(n.right)
	}
	inorder(m.root)
	return result
}

func main() {
	// TreeSet demo
	set := NewTreeSet()
	set.Add(50)
	set.Add(30)
	set.Add(70)
	set.Add(20)
	set.Add(40)

	fmt.Println("Set:", set.ToSlice())
	fmt.Println("Size:", set.Size())
	fmt.Println("Add 30 again:", set.Add(30))
	fmt.Println("Contains 40:", set.Contains(40))
	fmt.Println("Contains 45:", set.Contains(45))
	set.Remove(30)
	fmt.Println("After removing 30:", set.ToSlice())

	fmt.Println()

	// TreeMap demo
	ages := NewTreeMap()
	ages.Put("Eve", 25)
	ages.Put("Bob", 30)
	ages.Put("Alice", 28)
	ages.Put("Dave", 35)
	ages.Put("Carol", 22)

	fmt.Println("Keys (sorted):", ages.Keys())

	if age, found := ages.Get("Alice"); found {
		fmt.Printf("Alice's age: %d\n", age)
	}

	ages.Put("Alice", 29)
	if age, found := ages.Get("Alice"); found {
		fmt.Printf("Alice's new age: %d\n", age)
	}

	fmt.Println("\nAll entries (sorted by key):")
	for _, e := range ages.Entries() {
		fmt.Printf("  %s: %d\n", e.key, e.value)
	}
}
