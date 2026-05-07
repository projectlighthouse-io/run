fn find_single(nums: &[i32]) -> i32 {
    nums.iter().fold(0, |acc, &x| acc ^ x)
}

fn main() {
    let mut flags: u8 = 0b00000000;

    flags |= 1 << 0;
    flags |= 1 << 2;
    flags |= 1 << 4;

    println!("After setting:  {:08b} ({})", flags, flags);

    if flags & (1 << 2) != 0 {
        println!("Bit 2 is set");
    }

    flags &= !(1 << 2);
    println!("After clearing: {:08b} ({})", flags, flags);

    flags ^= 1 << 0;
    println!("After toggle:   {:08b} ({})", flags, flags);

    println!("{}", find_single(&[4, 1, 2, 1, 2])); // 4
}
