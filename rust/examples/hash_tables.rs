const TABLE_SIZE: usize = 8;

struct Entry {
    key: String,
    value: i32,
    next: Option<Box<Entry>>,
}

struct HashTable {
    buckets: Vec<Option<Box<Entry>>>,
    size: usize,
}

fn hash(key: &str) -> usize {
    let mut h: usize = 0;
    for ch in key.bytes() {
        h = h.wrapping_mul(31).wrapping_add(ch as usize);
    }
    h % TABLE_SIZE
}

impl HashTable {
    fn new() -> Self {
        let mut buckets = Vec::with_capacity(TABLE_SIZE);
        for _ in 0..TABLE_SIZE {
            buckets.push(None);
        }
        HashTable { buckets, size: 0 }
    }

    fn put(&mut self, key: &str, value: i32) {
        let idx = hash(key);
        let mut current = &mut self.buckets[idx];
        while let Some(entry) = current {
            if entry.key == key {
                entry.value = value;
                return;
            }
            current = &mut entry.next;
        }
        let new_entry = Box::new(Entry {
            key: key.to_string(),
            value,
            next: self.buckets[idx].take(),
        });
        self.buckets[idx] = Some(new_entry);
        self.size += 1;
    }

    fn get(&self, key: &str) -> Option<i32> {
        let idx = hash(key);
        let mut current = &self.buckets[idx];
        while let Some(entry) = current {
            if entry.key == key {
                return Some(entry.value);
            }
            current = &entry.next;
        }
        None
    }
}

fn main() {
    let mut ht = HashTable::new();
    ht.put("alice", 100);
    ht.put("bob", 200);
    ht.put("carol", 300);

    if let Some(val) = ht.get("bob") {
        println!("bob: {val}");
    }
}
