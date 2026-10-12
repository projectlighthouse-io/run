package main

import "fmt"

type ListNode struct {
	Val  int
	Next *ListNode
}

func reverseAlternateK(head *ListNode, k int) *ListNode {
	if head == nil {
		return nil
	}

	// Only reverse if a full group of k nodes remains; otherwise leave as-is.
	count := 0
	check := head
	for check != nil && count < k {
		check = check.Next
		count++
	}
	if count < k {
		return head
	}

	var prev *ListNode
	current := head
	for i := 0; i < k; i++ {
		next := current.Next
		current.Next = prev
		prev = current
		current = next
	}

	// head is now tail of the reversed group — connect to the skipped region
	head.Next = current

	// skip k nodes
	count = 0
	for current != nil && count < k-1 {
		current = current.Next
		count++
	}

	// recurse for the rest
	if current != nil {
		current.Next = reverseAlternateK(current.Next, k)
	}

	return prev
}

func build(vals []int) *ListNode {
	dummy := &ListNode{}
	cur := dummy
	for _, v := range vals {
		cur.Next = &ListNode{Val: v}
		cur = cur.Next
	}
	return dummy.Next
}

func show(h *ListNode) {
	for h != nil {
		fmt.Printf("%d ", h.Val)
		h = h.Next
	}
	fmt.Println()
}

func main() {
	show(reverseAlternateK(build([]int{1, 2, 3, 4, 5, 6, 7, 8}), 2))
	show(reverseAlternateK(build([]int{1, 2, 3, 4, 5, 6, 7, 8, 9, 10}), 2))
	show(reverseAlternateK(build([]int{1, 2, 3, 4, 5, 6, 7, 8}), 3))
	show(reverseAlternateK(build([]int{1}), 2))
	show(reverseAlternateK(nil, 2))
}
