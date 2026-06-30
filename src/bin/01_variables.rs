fn main() {
    // 預設不可變
    let x = 5;
    println!("x 的值是: {x}");

    // 想要改變，要加 mut
    let mut y = 5;
    println!("y 改變前: {y}");
    y = 6;
    println!("y 改變後: {y}");

    // 型別會自動推斷，但也可以明確標註
    let z: i32 = 10;
    println!("z (i32): {z}");

    // u8 是無號 8 位元整數，範圍 0~255
    let a: u8 = 255;
    println!("u8 最大值: {a}");

    // i8 是有號 8 位元整數，範圍 -128~127
    let b: i8 = -128;
    println!("i8 最小值: {b}");

    // i64 是integer 64的型別，範圍很大
    let c: i64 = -10000;
    println!("i64 的數值: {c}");

    // 小練習: 嘗試改變字串
    let mut s = String::from("This is a apple");
    s.push_str(" pie");
    print!("這是一個字串: {s}");
}
