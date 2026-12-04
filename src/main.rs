use std::io::{self, Read};

mod day1;
mod day2;
mod day3;

fn main() {
    let mut input = String::new();
    io::stdin()
        .read_to_string(&mut input)
        .expect("failed to read stdin");

    let map = day3::parse_input(input.trim());

    let result = day3::count_squares(&map);
    println!("{}", result);
}