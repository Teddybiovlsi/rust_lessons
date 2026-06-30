const MAX_POINTS: u32 = 100_000;

fn main() {
    println!("MAX_POINTS: {MAX_POINTS}");

    let x = 5;
    let x = x + 1; // shadowing: 用舊的 x 算出新的 x
    let x = x * 2;
    println!("x 經過兩次 shadowing 後: {x}");

    // shadowing 連型別都可以變，mut 做不到這件事
    let spaces = "   "; // &str
    let spaces = spaces.len(); // usize，型別整個換了
    println!("spaces 的型別變成數字: {spaces}");
}
