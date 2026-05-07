// solution 1: rc<refcell> with weak back-pointers to break ownership cycles.
// next pointers are strong (Rc) — they own the next node.
// prev pointers are weak (Weak) — they navigate without owning, preventing cycles.
use std::rc::{Rc, Weak};
use std::cell::RefCell;

type StrongLink<T> = Option<Rc<RefCell<Node<T>>>>;
type WeakLink<T> = Option<Weak<RefCell<Node<T>>>>;

struct Node<T> {
    value: T,
    prev: WeakLink<T>,
    next: StrongLink<T>,
}

struct DoublyLinkedList<T> {
    head: StrongLink<T>,
    tail: WeakLink<T>,
}

impl<T> DoublyLinkedList<T> {
    fn new() -> Self {
        DoublyLinkedList { head: None, tail: None }
    }

    fn push_back(&mut self, value: T) {
        let new_node = Rc::new(RefCell::new(Node {
            value,
            prev: None,
            next: None,
        }));

        match self.tail.take() {
            Some(old_tail) => {
                if let Some(old_tail_strong) = old_tail.upgrade() {
                    old_tail_strong.borrow_mut().next = Some(Rc::clone(&new_node));
                    new_node.borrow_mut().prev = Some(old_tail);
                }
            }
            None => {
                self.head = Some(Rc::clone(&new_node));
            }
        }

        self.tail = Some(Rc::downgrade(&new_node));
    }

    fn pop_front(&mut self) -> Option<T> {
        self.head.take().map(|old_head| {
            match old_head.borrow_mut().next.take() {
                Some(new_head) => {
                    new_head.borrow_mut().prev = None;
                    self.head = Some(new_head);
                }
                None => {
                    self.tail = None;
                }
            }
            // safe: old_head is the only strong reference after disconnecting it.
            // in production code, handle the Err case instead of panicking.
            // note: expect() cannot be used here because Rc<RefCell<Node<T>>> requires Debug.
            match Rc::try_unwrap(old_head) {
                Ok(inner) => inner.into_inner().value,
                Err(_) => panic!("node still has other strong references"),
            }
        })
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
