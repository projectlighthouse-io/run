// solution 3: arena allocation — nodes live in a Vec, links are indices.
// no pointers, no ownership ambiguity. the Vec is the single owner.
// free_list recycles slots from removed nodes to avoid unbounded Vec growth.

#[allow(dead_code)] // prev is part of the DLL structure; unused here since lesson only shows forward traversal
struct Node<T> {
    value: T,
    prev: Option<usize>,
    next: Option<usize>,
}

struct DoublyLinkedList<T> {
    nodes: Vec<Node<T>>,
    head: Option<usize>,
    tail: Option<usize>,
    free_list: Vec<usize>, // indices of removed nodes available for reuse
}

impl<T> DoublyLinkedList<T> {
    fn new() -> Self {
        DoublyLinkedList {
            nodes: Vec::new(),
            head: None,
            tail: None,
            free_list: Vec::new(),
        }
    }

    fn push_back(&mut self, value: T) {
        let new_idx = if let Some(idx) = self.free_list.pop() {
            self.nodes[idx] = Node { value, prev: self.tail, next: None };
            idx
        } else {
            let idx = self.nodes.len();
            self.nodes.push(Node { value, prev: self.tail, next: None });
            idx
        };

        if let Some(tail_idx) = self.tail {
            self.nodes[tail_idx].next = Some(new_idx);
        } else {
            self.head = Some(new_idx);
        }
        self.tail = Some(new_idx);
    }

    fn get(&self, idx: usize) -> Option<&T> {
        self.nodes.get(idx).map(|n| &n.value)
    }
}

fn main() {
    let mut list = DoublyLinkedList::new();
    list.push_back(10);
    list.push_back(20);
    list.push_back(30);

    // traverse forward from head using index links
    let mut current = list.head;
    while let Some(idx) = current {
        if let Some(val) = list.get(idx) {
            println!("{}", val); // prints 10, 20, 30
        }
        current = list.nodes[idx].next;
    }
}
