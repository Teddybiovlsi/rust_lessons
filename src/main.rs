// 練習: 流程控制 (if / loop / while / for)
fn main() {
    // 1. 寫一個 for 迴圈，從 1 跑到 100（含100），把每個數字依照規則印出來:
    for num in 1..101{
        if num % 3 == 0 && num % 5 == 0{
            println!("FizzBuzz");
        }
        else if num % 5 == 0 {
            println!("Buzz");
        }
        else if num % 3 == 0 {
            println!("Fizz")
        }
        else {
            println!("Num: {num}")
        }
    }
    //    - 可以被 3 整除 -> 印 "Fizz"
    //    - 可以被 5 整除 -> 印 "Buzz"
    //    - 可以同時被 3 和 5 整除 -> 印 "FizzBuzz"
    //    - 其他 -> 印數字本身
    //    (這是經典的 FizzBuzz 題目)
    // 2. 用 loop + break value 寫一個迴圈，找出第一個大於 50 且能被 7 整除的數字
    //    並把結果存到一個變數印出來
    let mut counter = 0;
    let result = loop{
        counter += 1;
        if counter % 7 == 0 && counter >= 50{
            break counter;
        }
    };
    println!("result: {result}");
    // 3. 額外挑戰: 用 let 搭配 if 表達式（不要用 if/else 寫五行），
    //    判斷一個數字是奇數還是偶數，把結果 ("奇數"/"偶數") 直接賦值給一個變數並印出
    for num in 1..10{
        let judge = if num % 2 == 0 {"偶數"} else {"奇數"};
        println!("數字: {num}是 {judge}")
    }

}
