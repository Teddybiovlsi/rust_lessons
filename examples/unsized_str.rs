fn first_char(s: &str) -> &str {
    &s[0..1] // 必須加 &，因為 s[0..1] 切出來的型別是 str（unsized），不能直接使用
    // s[0..1] // 取消註解會編譯失敗: expected `&str`, found `str`
}

fn main() {
    println!("{}", first_char("Hello"));

    // str 是 unsized type，沒有實作 Sized，不能單獨存在，只能透過 &str 使用
    // let x: str = *"Hello"; // 編譯失敗: the size for values of type `str` cannot be known at compilation time
}
