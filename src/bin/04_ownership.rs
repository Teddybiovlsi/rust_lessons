// 練習: Ownership (所有權)
fn main() {
    // 1. 宣告 let s1 = String::from("rust"); 然後 let s2 = s1;
    let s1 = String::from("rust");
    // let s2 = s1;
    //    印出 s2，再試著印出 s1，觀察編譯器的錯誤訊息
    // println!("S2: {s2}");
    // println!("S1: {s1}"); ^^ value borrowed here after move
    // 2. 修好上面的錯誤: 改成 let s2 = s1.clone();，這樣兩個變數各自擁有自己的資料
    let s2 = s1.clone();
    //    印出 s1 跟 s2，應該都能正常印出
    println!("S1: {s1}");
    println!("S2: {s2}");
    // 3. 對照組: 宣告 let n1 = 5; let n2 = n1;
    let n1 = 5;
    let n2 = n1;
    //    印出 n1 跟 n2，觀察為什麼這裡不會報錯（提示: i32 是 Copy 型別）
    println!("N1: {n1}");
    println!("N2: {n2}");
    // 4. 額外挑戰: 寫一個函式 fn take_ownership(s: String) { println!("{s}"); }
    //    呼叫它 take_ownership(s2)，再試著印出 s2，觀察函式呼叫也會發生所有權移動
    take_ownership(s2);
    // println!("S2所有權變更 {s2}"); ^^^^^^ this parameter takes ownership of the value
}

fn take_ownership(s: String) { println!("{s}"); }
