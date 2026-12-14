// #![allow(unused)]

use std::io::*;
type Reading<T> = Result<T>;

fn main() -> Result<()> {
    let m = get_input().unwrap();
    println!();
    println!("Your input : {}", m);

    Ok(())
}

fn get_input() -> Reading<String> {
    let mut input = String::new();
    stdin().read_line(&mut input)?;
    input = input.trim().to_string();
    Ok(input)
}
