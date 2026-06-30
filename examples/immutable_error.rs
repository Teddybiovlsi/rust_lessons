fn main() {
    let x = 5;
    println!("x: {x}");
    // x = 6; // 取消註解會編譯失敗: cannot assign twice to immutable variable `x`
    // 修法: 宣告時改成 let mut x = 5;

    let mut y = 5;
    println!("y 改變前: {y}");
    y = 6; // mut 變數可以重新賦值
    println!("y 改變後: {y}");
}
