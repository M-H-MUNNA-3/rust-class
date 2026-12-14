#![allow(unused)]
use std::{
    io::{Write, stdin, stdout},
    str::FromStr,
};
fn read_input() -> String {
    let mut input = String::new();
    stdin().read_line(&mut input).expect("Error reading input");

    input.trim().to_string()
}
fn read_number() -> u8 {
    let mut error_count = 0;
    let valid_age = loop {
        print!("What is your age ?: ");
        stdout().flush().expect("Some error flushing stdout...");
        let input = read_input();

        if let Some(age) = u8::from_str(&input).ok() {
            break age;
        } else if error_count == 3 {
            println!(
                "You've entered invalid age, for {error_count} times. returning age less than 18. "
            );
            break 17;
        } else {
            println!("You've entered invalid age, try again.: ");
            error_count += 1;
        }
    };
    valid_age
}

fn read_name() -> String {
    print!("What is your name ?: ");
    stdout().flush().expect("Some error flushing stdout...");
    read_input()
}

fn main() {
    let name = read_name();
    let age = read_number();
    if age < 18 {
        println!(
            "Hello: {}, being {} year's old, you aren't permitted to watch theses content. ",
            name, age
        );
        
    } else {
        println!(
            "Hello: {}, being {} year's old, you are permitted to watch theses content. ",
            name, age
        );
    }
}
