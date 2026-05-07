package main

import "fmt"

type Node struct {
	Value int
	Left  *Node
	Right *Node
}

func preorder(node *Node, result *[]int) {
	if node == nil {
		return
	}
	*result = append(*result, node.Value)
	preorder(node.Left, result)
	preorder(node.Right, result)
}

func inorder(node *Node, result *[]int) {
	if node == nil {
		return
	}
	inorder(node.Left, result)
	*result = append(*result, node.Value)
	inorder(node.Right, result)
}

func postorder(node *Node, result *[]int) {
	if node == nil {
		return
	}
	postorder(node.Left, result)
	postorder(node.Right, result)
	*result = append(*result, node.Value)
}

func levelOrder(root *Node) []int {
	if root == nil {
		return nil
	}
	var result []int
	queue := []*Node{root}
	for len(queue) > 0 {
		node := queue[0]
		queue = queue[1:]
		result = append(result, node.Value)
		if node.Left != nil {
			queue = append(queue, node.Left)
		}
		if node.Right != nil {
			queue = append(queue, node.Right)
		}
	}
	return result
}

func height(node *Node) int {
	if node == nil {
		return -1
	}
	left := height(node.Left)
	right := height(node.Right)
	if left > right {
		return left + 1
	}
	return right + 1
}

func size(node *Node) int {
	if node == nil {
		return 0
	}
	return 1 + size(node.Left) + size(node.Right)
}

func main() {
	//        1
	//       / \
	//      2   3
	//     / \   \
	//    4   5   6
	//   /
	//  7

	root := &Node{Value: 1}
	root.Left = &Node{Value: 2}
	root.Right = &Node{Value: 3}
	root.Left.Left = &Node{Value: 4}
	root.Left.Right = &Node{Value: 5}
	root.Right.Right = &Node{Value: 6}
	root.Left.Left.Left = &Node{Value: 7}

	var pre []int
	preorder(root, &pre)
	fmt.Println("Preorder: ", pre)

	var in []int
	inorder(root, &in)
	fmt.Println("Inorder:  ", in)

	var post []int
	postorder(root, &post)
	fmt.Println("Postorder:", post)

	fmt.Println("Level-order:", levelOrder(root))
	fmt.Println("Height:", height(root))
	fmt.Println("Size:", size(root))
}
