#![allow(unused)]

use std::io::*;
use std::str::FromStr;
#[derive(Debug)]
struct Address {
    street: String,
    house_number: i16,
    postal_code: String,
    city: String,
}
#[derive(Debug)]
struct Person {
    first_name: String,
    last_name: String,
    address: Address,
}

impl Person {
    fn new(f: String, l: String, a: Address) -> Self {
        Self {
            first_name: f,
            last_name: l,
            address: Address {
                street: a.street,
                house_number: a.house_number,
                postal_code: a.postal_code,
                city: a.city,
            },
        }
    }
    fn default() -> Self {
        Self {
            first_name: String::from("Alex"),
            last_name: String::from("Grey"),
            address: Self::default_address(),
        }
    }
    fn default_address() -> Address {
        Address {
            street: String::from("Morning Sun K.G School Streat"),
            house_number: 12,
            postal_code: String::from("5800"),
            city: String::from("Bogura"),
        }
    }
    fn print(&self) {
        println!("{:#?}", &self);
    }
}
fn read_input() -> Result<String> {
    let mut input = String::new();
    stdin().read_line(&mut input)?;
    input = input.trim().to_string();
    Ok(input)
}
fn clean_input() -> String {
    read_input().unwrap()
}

fn main() ->Result<()>{
    let p = Person::default();
    
    print!("First Name: ");
    stdout().flush()?;
    let f_name = clean_input();
    
    print!("Last Name: ");
    stdout().flush()?;
    let l_name = clean_input();

    let munna = Person::new(f_name, l_name, Person::default_address());
    p.print();
    munna.print();
    
    Ok(())
}
