package main

import "fmt"

type DynamicArray struct {
	data   []int
	length int
}

func NewDynamicArray() *DynamicArray {
	return &DynamicArray{
		data:   make([]int, 1),
		length: 0,
	}
}

func (d *DynamicArray) Append(value int) {
	if d.length == len(d.data) {
		newData := make([]int, len(d.data)*2)
		copy(newData, d.data)
		d.data = newData
	}
	d.data[d.length] = value
	d.length++
}

func (d *DynamicArray) Get(index int) (int, bool) {
	if index < 0 || index >= d.length {
		return 0, false
	}
	return d.data[index], true
}

func main() {
	arr := NewDynamicArray()

	for i := 0; i < 10; i++ {
		arr.Append(i * 10)
		fmt.Printf("Append %3d → length=%d, capacity=%d\n",
			i*10, arr.length, len(arr.data))
	}
}
