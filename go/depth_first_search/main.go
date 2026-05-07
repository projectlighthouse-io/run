package main

import "fmt"

type Node struct {
	Value int
	Left  *Node
	Right *Node
}

func dfsRecursive(node *Node, result *[]int) {
	if node == nil {
		return
	}
	*result = append(*result, node.Value)
	dfsRecursive(node.Left, result)
	dfsRecursive(node.Right, result)
}

func dfsIterative(root *Node) []int {
	if root == nil {
		return nil
	}

	var result []int
	stack := []*Node{root}

	for len(stack) > 0 {
		node := stack[len(stack)-1]
		stack = stack[:len(stack)-1]

		result = append(result, node.Value)

		if node.Right != nil {
			stack = append(stack, node.Right)
		}
		if node.Left != nil {
			stack = append(stack, node.Left)
		}
	}

	return result
}

func findPath(node *Node, target int, path []int) ([]int, bool) {
	if node == nil {
		return nil, false
	}

	path = append(path, node.Value)

	if node.Value == target {
		return path, true
	}

	if found, ok := findPath(node.Left, target, path); ok {
		return found, true
	}
	if found, ok := findPath(node.Right, target, path); ok {
		return found, true
	}

	return nil, false
}

func main() {
	//           1
	//         /   \
	//        2     3
	//       / \     \
	//      4   5     6
	//     /
	//    7

	root := &Node{Value: 1}
	root.Left = &Node{Value: 2}
	root.Right = &Node{Value: 3}
	root.Left.Left = &Node{Value: 4}
	root.Left.Right = &Node{Value: 5}
	root.Right.Right = &Node{Value: 6}
	root.Left.Left.Left = &Node{Value: 7}

	var recursive []int
	dfsRecursive(root, &recursive)
	fmt.Println("DFS recursive:", recursive)

	fmt.Println("DFS iterative:", dfsIterative(root))

	if path, found := findPath(root, 5, nil); found {
		fmt.Println("Path to 5:", path)
	}

	if path, found := findPath(root, 7, nil); found {
		fmt.Println("Path to 7:", path)
	}

	if _, found := findPath(root, 99, nil); !found {
		fmt.Println("Path to 99: not found")
	}
}
