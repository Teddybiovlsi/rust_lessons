// Rust 不需要前置宣告，函式定義在 main 上面或下面都能編譯
// 慣例: main() 放最上面（程式入口），輔助函式放下面（細節實作）
fn main() {
    shout("hello"); // 這時候 shout 還沒被定義，但沒關係
}

fn shout(s: &str) {
    println!("{}", s.to_uppercase());
}
