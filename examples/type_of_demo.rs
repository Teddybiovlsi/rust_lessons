fn type_of<T>(_: &T) -> &'static str {
    std::any::type_name::<T>()
}

fn main() {
    let guess: i32 = "42".parse().unwrap();
    println!("guess 的型別: {}", type_of(&guess));
}
