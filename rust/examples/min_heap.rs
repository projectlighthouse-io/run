struct MinHeap {
    data: Vec<i32>,
}

impl MinHeap {
    fn new() -> Self {
        MinHeap { data: Vec::new() }
    }

    fn len(&self) -> usize {
        self.data.len()
    }

    fn push(&mut self, val: i32) {
        self.data.push(val);
        let i = self.data.len() - 1;
        self.bubble_up(i);
    }

    fn pop(&mut self) -> Option<i32> {
        if self.data.is_empty() {
            return None;
        }
        let last = self.data.len() - 1;
        self.data.swap(0, last);
        let root = self.data.pop();
        if !self.data.is_empty() {
            self.bubble_down(0);
        }
        root
    }

    fn bubble_up(&mut self, mut i: usize) {
        while i > 0 {
            let parent = (i - 1) / 2;
            if self.data[i] >= self.data[parent] {
                break;
            }
            self.data.swap(i, parent);
            i = parent;
        }
    }

    fn bubble_down(&mut self, mut i: usize) {
        let n = self.data.len();
        loop {
            let mut smallest = i;
            let left = 2 * i + 1;
            let right = 2 * i + 2;

            if left < n && self.data[left] < self.data[smallest] {
                smallest = left;
            }
            if right < n && self.data[right] < self.data[smallest] {
                smallest = right;
            }
            if smallest == i {
                break;
            }
            self.data.swap(i, smallest);
            i = smallest;
        }
    }
}

fn main() {
    let mut h = MinHeap::new();
    for &v in &[8, 5, 3, 7, 2, 6] {
        h.push(v);
    }

    while h.len() > 0 {
        if let Some(val) = h.pop() {
            print!("{val} ");
        }
    }
    println!();
}
