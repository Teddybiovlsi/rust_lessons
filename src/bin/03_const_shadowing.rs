// 練習: const 常量 + shadowing
const MAX_LOGIN_ATTEMPTS: u32 = 3;

fn main() {
    // 1. 印出 MAX_LOGIN_ATTEMPTS
    println!("印出 MAX_LOGIN_ATTEMPTS {MAX_LOGIN_ATTEMPTS}");
    // 2. 宣告一個 let guess = "42"（這是 &str，使用者輸入通常長這樣）
    let guess = "42";
    //    用 shadowing 把它轉成數字型別: let guess: i32 = guess.parse().unwrap();
    let guess: i32 = guess.parse().unwrap();
    //    印出轉換後的 guess 和它的型別是數字
    println!("轉換後的變數 {guess}");
    println!("轉換後的變數型別 {}", type_of(&guess))
    // 3. 額外挑戰: 試著把 const MAX_LOGIN_ATTEMPTS 加上 mut 看看會發生什麼事（編譯後再拿掉）
    // 練習完畢, 會出現cannot be mutable
}

fn type_of<T>(_: &T) -> &'static str {
    std::any::type_name::<T>()
}
