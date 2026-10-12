use std::collections::BinaryHeap;
use std::cmp::Reverse;

fn min_meeting_rooms_heap(intervals: &[[i32; 2]]) -> i32 {
    if intervals.is_empty() {
        return 0;
    }
    let mut iv: Vec<[i32; 2]> = intervals.to_vec();
    iv.sort_by_key(|x| x[0]);

    let mut end_heap: BinaryHeap<Reverse<i32>> = BinaryHeap::new();
    let mut max_rooms = 0;

    for m in iv {
        while let Some(&Reverse(min_end)) = end_heap.peek() {
            if min_end <= m[0] {
                end_heap.pop();
            } else {
                break;
            }
        }
        end_heap.push(Reverse(m[1]));
        if end_heap.len() as i32 > max_rooms {
            max_rooms = end_heap.len() as i32;
        }
    }
    max_rooms
}

fn main() {
    let t1 = [[1, 100], [2, 3], [50, 60], [200, 300]];
    let t2 = [[1, 2], [3, 4], [5, 6]];
    let t3 = [[0, 30], [5, 10], [15, 20]];
    println!("{} {} {}", min_meeting_rooms_heap(&t1), min_meeting_rooms_heap(&t2), min_meeting_rooms_heap(&t3));
}
