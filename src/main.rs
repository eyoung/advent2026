use std::io::{self, Read};

mod day1;
mod day2;

fn main() {
    let mut input = String::new();
    io::stdin()
        .read_to_string(&mut input)
        .expect("failed to read stdin");

    let program = day2::rearrange_for_max_distance(input.trim());

    let result = day2::calculate_distance(&program);
    println!("{}", result);
}