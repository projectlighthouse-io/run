fn main() {
    let mut stack: Vec<i32> = Vec::new();

    stack.push(10);
    stack.push(20);
    stack.push(30);

    println!("Size: {}", stack.len());

    if let Some(top) = stack.last() {
        println!("Top: {top}");
    }

    if let Some(val) = stack.pop() {
        println!("Popped: {val}");
    }

    if let Some(top) = stack.last() {
        println!("New top: {top}");
    }
}
