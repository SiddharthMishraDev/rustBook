fn main() {
    let guess: u32 = "42".parse().expect("Not a number");
    let tup: (i32, f64, u8) = (500, 6.4, 1);
    let (x, y, z) = tup;
    let a :[i32;5]= [1, 2, 3, 4, 5];
    let first=a[0];
    let second=a[1];
}
