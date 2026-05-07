package main

import "fmt"

type Node struct {
	Value int
	Next  *Node
}

type LinkedList struct {
	head *Node
	size int
}

func (l *LinkedList) Prepend(value int) {
	l.head = &Node{Value: value, Next: l.head}
	l.size++
}

func (l *LinkedList) Append(value int) {
	newNode := &Node{Value: value}
	l.size++

	if l.head == nil {
		l.head = newNode
		return
	}

	current := l.head
	for current.Next != nil {
		current = current.Next
	}
	current.Next = newNode
}

func (l *LinkedList) DeleteAt(index int) error {
	if index < 0 || index >= l.size {
		return fmt.Errorf("index %d out of bounds (size %d)", index, l.size)
	}

	if index == 0 {
		l.head = l.head.Next
		l.size--
		return nil
	}

	prev := l.head
	for i := 0; i < index-1; i++ {
		prev = prev.Next
	}
	prev.Next = prev.Next.Next
	l.size--
	return nil
}

func (l *LinkedList) Get(index int) (int, error) {
	if index < 0 || index >= l.size {
		return 0, fmt.Errorf("index %d out of bounds (size %d)", index, l.size)
	}

	current := l.head
	for i := 0; i < index; i++ {
		current = current.Next
	}
	return current.Value, nil
}

func (l *LinkedList) String() string {
	if l.head == nil {
		return "[]"
	}

	result := "["
	current := l.head
	for current != nil {
		result += fmt.Sprintf("%d", current.Value)
		if current.Next != nil {
			result += " -> "
		}
		current = current.Next
	}
	return result + "]"
}

func main() {
	list := &LinkedList{}

	list.Prepend(30)
	list.Prepend(20)
	list.Prepend(10)
	fmt.Println(list) // [10 -> 20 -> 30]

	list.Append(40)
	fmt.Println(list) // [10 -> 20 -> 30 -> 40]

	list.DeleteAt(1)
	fmt.Println(list) // [10 -> 30 -> 40]

	val, _ := list.Get(1)
	fmt.Println("Value at index 1:", val) // 30
}
