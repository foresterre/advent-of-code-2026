#[path = "7a.rs"]
mod a;
#[path = "7b.rs"]
mod b;

fn main() {
    let input = include_str!("input/7.txt");

    println!("a: {}", a::run(input));
    println!("b: {}", b::run(input));
}
