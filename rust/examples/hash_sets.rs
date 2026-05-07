use std::collections::HashSet;

fn main() {
    let mut set = HashSet::new();

    set.insert("alice");
    set.insert("bob");

    if set.contains("alice") {
        println!("alice is in the set");
    }

    set.remove("alice");

    if !set.contains("alice") {
        println!("alice is not in the set");
    }
}
