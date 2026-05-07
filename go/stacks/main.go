package main

import "fmt"

type Stack[T any] struct {
	data []T
}

func (s *Stack[T]) Push(value T) {
	s.data = append(s.data, value)
}

func (s *Stack[T]) Pop() (T, bool) {
	if len(s.data) == 0 {
		var zero T
		return zero, false
	}
	top := s.data[len(s.data)-1]
	var zero T
	s.data[len(s.data)-1] = zero // clear reference to allow GC of pointer types
	s.data = s.data[:len(s.data)-1]
	return top, true
}

func (s *Stack[T]) Peek() (T, bool) {
	if len(s.data) == 0 {
		var zero T
		return zero, false
	}
	return s.data[len(s.data)-1], true
}

func (s *Stack[T]) IsEmpty() bool {
	return len(s.data) == 0
}

func (s *Stack[T]) Size() int {
	return len(s.data)
}

func main() {
	var stack Stack[int]

	stack.Push(10)
	stack.Push(20)
	stack.Push(30)

	fmt.Println("Size:", stack.Size())

	if val, ok := stack.Peek(); ok {
		fmt.Println("Top:", val)
	}

	if val, ok := stack.Pop(); ok {
		fmt.Println("Popped:", val)
	}

	if val, ok := stack.Peek(); ok {
		fmt.Println("New top:", val)
	}
}
