fn main() {
    let arr = [1, 2, 3, 4, 5];
    let i = get_index();
    println!("{}", arr[i]); // panics: index out of bounds
}

fn get_index() -> usize {
    10 // out of bounds!
}
