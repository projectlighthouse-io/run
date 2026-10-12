#[derive(Debug)]
struct ListNode {
    val: i32,
    next: Option<Box<ListNode>>,
}

fn build(vals: &[i32]) -> Option<Box<ListNode>> {
    let mut head: Option<Box<ListNode>> = None;
    for &v in vals.iter().rev() {
        head = Some(Box::new(ListNode { val: v, next: head }));
    }
    head
}

fn show(mut head: &Option<Box<ListNode>>) {
    while let Some(node) = head {
        print!("{} ", node.val);
        head = &node.next;
    }
    println!();
}

// Problem 4: reverse alternating k-group, safe Rust via Vec rebuild.
fn reverse_alternate_k(head: Option<Box<ListNode>>, k: usize) -> Option<Box<ListNode>> {
    // Collect values so we can index without fighting the borrow checker.
    let mut vals = Vec::new();
    let mut cur = head;
    while let Some(node) = cur {
        vals.push(node.val);
        cur = node.next;
    }

    let n = vals.len();
    let mut i = 0;
    let mut reverse = true; // first group reverses, then alternate
    while i < n {
        if reverse && i + k <= n {
            vals[i..i + k].reverse();
        }
        // a trailing group shorter than k is left as-is (matches reverse_every_k)
        i += k;
        reverse = !reverse;
    }

    build(&vals)
}

// Problem 5: reorder list L0 -> Ln -> L1 -> Ln-1 -> ... via Vec + two pointers.
fn reorder_list(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    let mut vals = Vec::new();
    let mut cur = head;
    while let Some(node) = cur {
        vals.push(node.val);
        cur = node.next;
    }

    let mut out = Vec::with_capacity(vals.len());
    let (mut lo, mut hi) = (0usize, vals.len());
    while lo < hi {
        out.push(vals[lo]);
        lo += 1;
        if lo < hi {
            hi -= 1;
            out.push(vals[hi]);
        }
    }

    build(&out)
}

fn main() {
    show(&reverse_alternate_k(build(&[1, 2, 3, 4, 5, 6, 7, 8]), 2));
    show(&reverse_alternate_k(build(&[1, 2, 3, 4, 5, 6, 7, 8]), 3));
    show(&reverse_alternate_k(build(&[1]), 2));
    show(&reverse_alternate_k(build(&[]), 2));
    show(&reorder_list(build(&[1, 2, 3, 4, 5, 6])));
    show(&reorder_list(build(&[1, 2, 3, 4, 5])));
}
