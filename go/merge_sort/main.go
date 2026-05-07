package main

import (
	"cmp"
	"fmt"
)

func MergeSort[T cmp.Ordered](arr []T) []T {
	if len(arr) <= 1 {
		return arr
	}

	mid := len(arr) / 2
	left := MergeSort(arr[:mid])
	right := MergeSort(arr[mid:])

	return Merge(left, right)
}

func Merge[T cmp.Ordered](left, right []T) []T {
	result := make([]T, 0, len(left)+len(right))
	i, j := 0, 0

	for i < len(left) && j < len(right) {
		if left[i] <= right[j] {
			result = append(result, left[i])
			i++
		} else {
			result = append(result, right[j])
			j++
		}
	}

	result = append(result, left[i:]...)
	result = append(result, right[j:]...)
	return result
}

func main() {
	ints := []int{38, 27, 43, 3, 9, 82, 10}
	fmt.Println("Integers:", MergeSort(ints))

	floats := []float64{3.14, 1.41, 2.72, 1.73}
	fmt.Println("Floats:  ", MergeSort(floats))

	strings := []string{"banana", "apple", "cherry", "date"}
	fmt.Println("Strings: ", MergeSort(strings))
}
