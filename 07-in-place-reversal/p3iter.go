package main

import "fmt"

type ListNode struct {
	Val  int
	Next *ListNode
}

func reverseEveryKIterative(head *ListNode, k int) *ListNode {
	dummy := &ListNode{Next: head}
	groupPrev := dummy

	for {
		// find the kth node from groupPrev
		kth := groupPrev
		for i := 0; i < k && kth != nil; i++ {
			kth = kth.Next
		}
		if kth == nil {
			break // fewer than k nodes remain — leave as-is
		}

		groupNext := kth.Next

		// reverse the group [groupPrev.Next .. kth]
		prev, current := groupNext, groupPrev.Next
		for current != groupNext {
			next := current.Next
			current.Next = prev
			prev = current
			current = next
		}

		// reconnect: groupPrev.Next was the group's old head, now its tail
		oldHead := groupPrev.Next
		groupPrev.Next = kth
		groupPrev = oldHead
	}

	return dummy.Next
}

func build(vals []int) *ListNode {
	d := &ListNode{}
	c := d
	for _, v := range vals {
		c.Next = &ListNode{Val: v}
		c = c.Next
	}
	return d.Next
}
func show(h *ListNode) {
	for h != nil {
		fmt.Printf("%d ", h.Val)
		h = h.Next
	}
	fmt.Println()
}

func main() {
	show(reverseEveryKIterative(build([]int{1, 2, 3, 4, 5, 6, 7, 8}), 3))
	show(reverseEveryKIterative(build([]int{1, 2, 3, 4, 5, 6}), 2))
	show(reverseEveryKIterative(build([]int{1, 2, 3}), 5))
}
