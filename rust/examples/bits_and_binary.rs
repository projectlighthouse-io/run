fn popcount(mut x: u64) -> u32 {
    let mut count = 0;
    while x != 0 {
        count += (x & 1) as u32;
        x >>= 1;
    }
    count
}
// note: Rust provides x.count_ones() as a built-in

fn main() {
    let val: u32 = 0x01020304;

    let be = val.to_be_bytes();
    println!("Big-endian:    {:02X?}", be);

    let le = val.to_le_bytes();
    println!("Little-endian: {:02X?}", le);

    println!("{}", popcount(0b10110011)); // 5
    println!("{}", popcount(0b00000000)); // 0
    println!("{}", popcount(0b11111111)); // 8
}
