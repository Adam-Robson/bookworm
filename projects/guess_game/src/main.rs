use std::io;
use std::cmp::Ordering;
use rand::prelude::*;
pub mod guess;

use guess::Guess;

fn secret_number() -> i32 {
    rand::rng().random_range(1..=100)
}

fn get_guess() -> Guess {
    let mut guess = String::new();

    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");

    match guess.trim().parse() {
        Ok(num) if (1..=100).contains(&num) => Guess::new(num),
        Ok(_) => {
            println!("Please enter a valid number.");
            get_guess()
        },
        Err(_) => {
            println!("Please enter a valid number.");
            get_guess()
        },
    }
}

fn compare_guess(guess: &Guess, secret: i32) -> Ordering {
    match guess.value().cmp(&secret) {
        Ordering::Less => {
            println!("Too small!");
            Ordering::Less
        },
        Ordering::Greater => {
            println!("Too big!");
            Ordering::Greater
        },
        Ordering::Equal => {
            println!("You win!");
            Ordering::Equal
        }
    }
}

fn main() {
    println!("================");
    println!("Guess the number!");
    println!("================");

    let secret = secret_number();
    loop {
        let guess = get_guess();
        if compare_guess(&guess, secret) == Ordering::Equal {
            break;
        }
    }
}
