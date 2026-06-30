fn main() {
    // &str: 字面值，固定大小，不能原地修改
    let s = "This is a apple";
    // s.push_str(" pie"); // 編譯失敗: no method named `push_str` found for `&str`

    // String: heap 配置，擁有資料，可以原地修改
    let mut s = String::from(s);
    s.push_str(" pie");
    println!("{s}");
}
