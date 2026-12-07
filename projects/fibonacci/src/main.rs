use std::io;

fn fibonacci(n: u32) -> u128 {
    let mut a = 0;
    let mut b = 1;

    for _ in 0..n {
        let next = a + b;
        a = b;
        b = next;
    }
    a
}

fn main() {
    println!("Fibonacci!");
    let n: u32 = loop {
        println!("Select a number (1 - 100):");
        let mut input = String::new();
        if io::stdin().read_line(&mut input).is_err() {
            println!("Failed to read line.");
            continue;
        }
        match input.trim().parse() {
            Ok(value) => if (1..=100).contains(&value) {
                break value
            } else {
                println!("Please enter a number between 1 and 100.");
            }
            Err(_) => println!("Please enter a valid number."),
        }

    };
    println!("Fibonacci of {} is {}", n, fibonacci(n));
}


