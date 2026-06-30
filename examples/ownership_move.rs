fn main() {
    let s1 = String::from("hello");
    let s2 = s1; // s1 的所有權「移動 (move)」給了 s2

    println!("s2: {s2}");
    // println!("s1: {s1}"); // 取消註解後會編譯失敗: borrow of moved value `s1`
    // 原因: String 存在 heap 上，賦值是 move 不是複製，
    // 避免 s1、s2 同時擁有同一塊記憶體 (double free 問題)

    // 對照組: i32 是 Copy 型別，存在 stack 上，賦值是複製，不會 move
    let n1 = 5;
    let n2 = n1;
    println!("n1: {n1}, n2: {n2}"); // 兩個都能正常印出
}
