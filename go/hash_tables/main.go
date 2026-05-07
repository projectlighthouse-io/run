package main

import "fmt"

const tableSize = 8

type entry struct {
	key   string
	value int
	next  *entry
}

type HashTable struct {
	buckets [tableSize]*entry
	size    int
}

func hash(key string) int {
	h := 0
	for _, ch := range key {
		h = h*31 + int(ch)
	}
	if h < 0 {
		h = -h
	}
	return h % tableSize
}

func (ht *HashTable) Put(key string, value int) {
	idx := hash(key)
	for e := ht.buckets[idx]; e != nil; e = e.next {
		if e.key == key {
			e.value = value
			return
		}
	}
	ht.buckets[idx] = &entry{key: key, value: value, next: ht.buckets[idx]}
	ht.size++
}

func (ht *HashTable) Get(key string) (int, bool) {
	idx := hash(key)
	for e := ht.buckets[idx]; e != nil; e = e.next {
		if e.key == key {
			return e.value, true
		}
	}
	return 0, false
}

func (ht *HashTable) Delete(key string) bool {
	idx := hash(key)
	var prev *entry
	for e := ht.buckets[idx]; e != nil; e = e.next {
		if e.key == key {
			if prev == nil {
				ht.buckets[idx] = e.next
			} else {
				prev.next = e.next
			}
			ht.size--
			return true
		}
		prev = e
	}
	return false
}

func main() {
	ht := &HashTable{}
	ht.Put("alice", 100)
	ht.Put("bob", 200)
	ht.Put("carol", 300)

	if val, ok := ht.Get("bob"); ok {
		fmt.Printf("bob: %d\n", val)
	}

	ht.Delete("bob")
	if _, ok := ht.Get("bob"); !ok {
		fmt.Println("bob: not found")
	}
}
