package main

import "fmt"

// --- LinkedListQueue ---

type Node struct {
	Value int
	Next  *Node
}

type LinkedListQueue struct {
	front *Node
	back  *Node
	size  int
}

func NewLinkedListQueue() *LinkedListQueue {
	return &LinkedListQueue{}
}

func (q *LinkedListQueue) Enqueue(value int) {
	newNode := &Node{Value: value}
	if q.back == nil {
		q.front = newNode
		q.back = newNode
	} else {
		q.back.Next = newNode
		q.back = newNode
	}
	q.size++
}

func (q *LinkedListQueue) Dequeue() (int, bool) {
	if q.front == nil {
		return 0, false
	}
	value := q.front.Value
	q.front = q.front.Next
	if q.front == nil {
		q.back = nil
	}
	q.size--
	return value, true
}

func (q *LinkedListQueue) Peek() (int, bool) {
	if q.front == nil {
		return 0, false
	}
	return q.front.Value, true
}

func (q *LinkedListQueue) IsEmpty() bool { return q.size == 0 }
func (q *LinkedListQueue) Size() int     { return q.size }

// --- CircularQueue ---

type CircularQueue struct {
	data  []int
	front int
	back  int
	count int
}

func NewCircularQueue(capacity int) *CircularQueue {
	return &CircularQueue{data: make([]int, capacity)}
}

func (q *CircularQueue) Enqueue(value int) bool {
	if q.IsFull() {
		return false
	}
	q.data[q.back] = value
	q.back = (q.back + 1) % len(q.data)
	q.count++
	return true
}

func (q *CircularQueue) Dequeue() (int, bool) {
	if q.IsEmpty() {
		return 0, false
	}
	value := q.data[q.front]
	q.front = (q.front + 1) % len(q.data)
	q.count--
	return value, true
}

func (q *CircularQueue) Peek() (int, bool) {
	if q.IsEmpty() {
		return 0, false
	}
	return q.data[q.front], true
}

func (q *CircularQueue) IsEmpty() bool  { return q.count == 0 }
func (q *CircularQueue) IsFull() bool   { return q.count == len(q.data) }
func (q *CircularQueue) Size() int      { return q.count }
func (q *CircularQueue) Capacity() int  { return len(q.data) }

func (q *CircularQueue) String() string {
	if q.IsEmpty() {
		return "Queue: empty"
	}
	result := "Queue: front->["
	for i := 0; i < q.count; i++ {
		idx := (q.front + i) % len(q.data)
		if i > 0 {
			result += " "
		}
		result += fmt.Sprintf("%d", q.data[idx])
	}
	result += "]<-back"
	return result
}

func main() {
	fmt.Println("=== LinkedListQueue ===")
	q := NewLinkedListQueue()
	q.Enqueue(10)
	q.Enqueue(20)
	q.Enqueue(30)
	fmt.Println("Size:", q.Size())
	if val, ok := q.Peek(); ok {
		fmt.Println("Front:", val)
	}
	if val, ok := q.Dequeue(); ok {
		fmt.Println("Dequeued:", val)
	}
	if val, ok := q.Peek(); ok {
		fmt.Println("New front:", val)
	}

	fmt.Println()
	fmt.Println("=== CircularQueue ===")
	cq := NewCircularQueue(5)
	cq.Enqueue(10)
	cq.Enqueue(20)
	cq.Enqueue(30)
	fmt.Println(cq)

	val, _ := cq.Dequeue()
	fmt.Printf("Dequeued: %d\n", val)
	fmt.Println(cq)

	cq.Enqueue(40)
	cq.Enqueue(50)
	cq.Enqueue(60)
	fmt.Println(cq)

	fmt.Printf("Full: %v\n", cq.IsFull())
	success := cq.Enqueue(70)
	fmt.Printf("Enqueue when full: %v\n", success)

	for !cq.IsEmpty() {
		val, _ := cq.Dequeue()
		fmt.Printf("Dequeued: %d\n", val)
	}
}
