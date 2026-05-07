use std::cmp::Ordering;
use std::collections::BinaryHeap;

#[derive(Eq, PartialEq)]
struct Item {
    value: String,
    priority: i32,
}

// BinaryHeap is a max-heap. Reverse comparison so smallest priority comes out first.
impl Ord for Item {
    fn cmp(&self, other: &Self) -> Ordering {
        other.priority.cmp(&self.priority)
    }
}

impl PartialOrd for Item {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn main() {
    let mut pq = BinaryHeap::new();

    pq.push(Item { value: "low-priority task".into(), priority: 5 });
    pq.push(Item { value: "critical alert".into(), priority: 1 });
    pq.push(Item { value: "normal request".into(), priority: 3 });

    while let Some(item) = pq.pop() {
        println!("priority={} value={:?}", item.priority, item.value);
    }
}
