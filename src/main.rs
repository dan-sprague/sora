use sora::interpret;
use std::collections::HashMap;

fn main() {
    let mut env = HashMap::new();

    println!("{:?}", interpret(&mut env, "let mass = 5.0"));
    println!("{:?}", interpret(&mut env, "let velocity = 10.0"));
    println!("{:?}", interpret(&mut env, "mass * velocity"));
}
