fn greet(name: &str) {
    println!("哈囉, {name}!");
}

fn main() {
    // 1. 字串字面值，本身就是 &str
    greet("Ted");

    // 2. String 也可以傳進去，只要借用 &
    let owned = String::from("小明");
    greet(&owned);

    // 3. 字串切片 (slice)：只取一部分，不複製整段資料
    let sentence = String::from("Hello Rust World");
    let first_word: &str = &sentence[0..5];
    println!("第一個字: {first_word}");
}
