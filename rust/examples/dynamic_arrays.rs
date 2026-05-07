fn main() {
    let mut v: Vec<i32> = Vec::new();

    for i in 0..10 {
        v.push(i * 10);
        println!("push {:3} → len={}, capacity={}", i * 10, v.len(), v.capacity());
    }
}
