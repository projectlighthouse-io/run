struct ListNode {
    val: i32,
    next: *mut ListNode,
}

fn has_cycle(head: *mut ListNode) -> bool {
    let mut slow = head;
    let mut fast = head;

    unsafe {
        while !fast.is_null() && !(*fast).next.is_null() {
            slow = (*slow).next;            // one step
            fast = (*(*fast).next).next;    // two steps
            if slow == fast {
                return true;
            }
        }
    }
    false
}

fn main() {
    unsafe {
        let mut nodes: Vec<Box<ListNode>> = (1..=6)
            .map(|v| Box::new(ListNode { val: v, next: std::ptr::null_mut() }))
            .collect();
        let mut ptrs: Vec<*mut ListNode> = nodes.iter_mut().map(|b| &mut **b as *mut ListNode).collect();
        for i in 0..ptrs.len() - 1 {
            (*ptrs[i]).next = ptrs[i + 1];
        }
        // no cycle yet
        assert_eq!(has_cycle(ptrs[0]), false);
        // point node 6 -> node 3 (index 2)
        (*ptrs[5]).next = ptrs[2];
        assert_eq!(has_cycle(ptrs[0]), true);
        println!("ok");
    }
}
