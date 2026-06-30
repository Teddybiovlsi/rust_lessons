fn main() {
    let n1 = 5;
    let mut n2 = n1; // 複製一份新的 5 給 n2，n1、n2 從此互不相干
    println!("修改前 n1: {n1}, n2: {n2}");
    n2 = 10; // 改 n2，完全不影響 n1
    println!("修改後 n1: {n1}, n2: {n2}"); // n1 還是 5，n2 變成 10
}
