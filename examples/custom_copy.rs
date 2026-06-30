#[derive(Copy, Clone, Debug)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let p1 = Point { x: 1, y: 2 };
    let p2 = p1; // 因為 Point 標記了 Copy，這裡是複製，不是 move

    println!("p1: {:?}", p1); // p1 還能正常使用，沒有被搬走
    println!("p2: {:?}", p2);
}
