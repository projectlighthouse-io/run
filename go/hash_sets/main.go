package main

import "fmt"

func main() {
	// Go has no built-in set type. The idiomatic approach
	// uses map[T]struct{} — struct{} takes zero bytes.
	set := make(map[string]struct{})

	set["alice"] = struct{}{}
	set["bob"] = struct{}{}

	if _, ok := set["alice"]; ok {
		fmt.Println("alice is in the set")
	}

	delete(set, "alice")

	if _, ok := set["alice"]; !ok {
		fmt.Println("alice is not in the set")
	}
}
