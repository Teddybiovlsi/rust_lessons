fn main() {
    let number = 6;

    // 一般的 if/else if/else
    if number % 4 == 0 {
        println!("number 可以被 4 整除");
    } else if number % 3 == 0 {
        println!("number 可以被 3 整除");
    } else {
        println!("number 不能被 3 或 4 整除");
    }

    // if 是表達式，可以直接賦值（兩個分支的型別必須一致）
    let condition = true;
    let value = if condition { 5 } else { 6 };
    println!("value: {value}");

    // 注意: 兩個分支型別不一致會編譯失敗
    // let value = if condition { 5 } else { "six" }; // 編譯失敗: `if` and `else` have incompatible types
}
