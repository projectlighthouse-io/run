// solution 2: raw pointers — manual memory management, no ownership overhead.
// Box::into_raw transfers ownership to a raw pointer.
// Box::from_raw reclaims it when popping (triggers drop).
// the Drop impl ensures no leaks when the list goes out of scope.
use std::ptr;

struct Node<T> {
    value: T,
    prev: *mut Node<T>,
    next: *mut Node<T>,
}

struct DoublyLinkedList<T> {
    head: *mut Node<T>,
    tail: *mut Node<T>,
}

impl<T> DoublyLinkedList<T> {
    fn new() -> Self {
        DoublyLinkedList {
            head: ptr::null_mut(),
            tail: ptr::null_mut(),
        }
    }

    fn push_back(&mut self, value: T) {
        let new_node = Box::into_raw(Box::new(Node {
            value,
            prev: self.tail,
            next: ptr::null_mut(),
        }));

        unsafe {
            if !self.tail.is_null() {
                (*self.tail).next = new_node;
            } else {
                self.head = new_node;
            }
        }
        self.tail = new_node;
    }

    fn pop_front(&mut self) -> Option<T> {
        if self.head.is_null() {
            return None;
        }

        unsafe {
            let old_head = Box::from_raw(self.head);
            self.head = old_head.next;

            if self.head.is_null() {
                self.tail = ptr::null_mut();
            } else {
                (*self.head).prev = ptr::null_mut();
            }

            Some(old_head.value)
        }
    }
}

impl<T> Drop for DoublyLinkedList<T> {
    fn drop(&mut self) {
        while self.pop_front().is_some() {}
    }
}

fn main() {
    let mut list = DoublyLinkedList::new();
    list.push_back(1);
    list.push_back(2);
    list.push_back(3);

    while let Some(val) = list.pop_front() {
        println!("{}", val); // prints 1, 2, 3
    }
}
