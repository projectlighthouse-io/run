package main

import (
	"encoding/binary"
	"fmt"
)

func popcount(x uint64) int {
	count := 0
	for x != 0 {
		count += int(x & 1)
		x >>= 1
	}
	return count
}

func main() {
	val := uint32(0x01020304)
	buf := make([]byte, 4)

	binary.BigEndian.PutUint32(buf, val)
	fmt.Printf("Big-endian:    %X\n", buf)

	binary.LittleEndian.PutUint32(buf, val)
	fmt.Printf("Little-endian: %X\n", buf)

	fmt.Println(popcount(0b10110011)) // 5
	fmt.Println(popcount(0b00000000)) // 0
	fmt.Println(popcount(0b11111111)) // 8
}
