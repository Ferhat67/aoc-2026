#![allow(unused_variables)]
mod day01;

use std::env;
use chrono::Datelike;

fn main() {
    let args: Vec<String> = env::args().collect();
    let day = if args.len() > 1 {
        args[1].parse::<i32>().unwrap_or_else(|_| {
            println!("Invalid day number");
            std::process::exit(1);
        })
    } else {
        chrono::Utc::now().day() as i32
    };

    match day {
        1 => day01::day01(),
        2..=25 => println!("Day {} not implemented yet", day),
        _ => println!("Invalid day: {}", day),
    }
}