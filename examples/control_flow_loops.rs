fn main() {
    // loop: 無限迴圈，要用 break 跳出。break 後面可以接值，當作整個 loop 的回傳值！
    let mut counter = 0;
    let result = loop {
        counter += 1;
        if counter == 5 {
            break counter * 2; // 跳出迴圈，並把值回傳給 result
        }
    };
    println!("loop 結果: {result}");

    // while: 條件式迴圈，跟其他語言一樣
    let mut n = 3;
    while n != 0 {
        println!("倒數: {n}");
        n -= 1;
    }

    // for: 走訪一個集合，最常用、最安全（不會有 index 越界問題）
    let arr = [10, 20, 30];
    for element in arr {
        println!("元素: {element}");
    }

    // for + 範圍 (range)，常用來重複執行 n 次
    for i in 1..4 {
        println!("range: {i}"); // 1, 2, 3 (1..4 不包含 4)
    }
}
