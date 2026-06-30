fn main() {
    // 練習: 寫一個用 &str 當參數的函式
    // 1. 寫一個函式 fn shout(s: &str)，把傳進來的文字轉成大寫並印出來（提示: .to_uppercase()）
    // 2. 在 main 裡分別用「字串字面值」跟「String 變數」呼叫這個函式，證明兩種都能傳進去
    // 字串字面值
    shout("This is the first function");
    shout(&String::from("this is the string value"));
    
    // 3. 額外挑戰: 寫一個函式 fn first_char(s: &str) -> &str，回傳字串的第一個字（用切片 &s[0..1]）
    let s = first_char("Hello from Ted");
    println!("After Slice char {s}")
}

// 1. 寫一個函式 fn shout(s: &str)，把傳進來的文字轉成大寫並印出來（提示: .to_uppercase()）
fn shout(s: &str) {
    let s_upper = s.to_uppercase();
    println!("轉換大寫後的字串為: {s_upper}")
}

// 3. 額外挑戰: 寫一個函式 fn first_char(s: &str) -> &str，回傳字串的第一個字（用切片 &s[0..1]）
fn first_char(s: &str) -> &str {
    &s[0..1]
}