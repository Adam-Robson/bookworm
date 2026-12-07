use std::io;


fn c_to_f(c: f64) -> f64 {
    c * 9.0 / 5.0 + 32.0
}

fn f_to_c(f: f64) -> f64 {
    (f - 32.0) * 5.0 / 9.0
}

fn c_to_k(c: f64) -> f64 {
    c + 273.15
}

fn k_to_c(k: f64) -> f64 {
    k - 273.15
}

fn f_to_k(f: f64) -> f64 {
    c_to_k(f_to_c(f))
}

fn k_to_f(k: f64) -> f64 {
    c_to_f(k_to_c(k))
}

fn main() {
    println!("Temperature Converter!");
    println!("Enter the starting temperature unit (C (Celsius), F (Fahrenheit), or K (Kelvin)).");
    let start_unit: String = loop {
        let mut input: String = String::new();
        if io::stdin().read_line(&mut input).is_err() {
                println!("Failed to read line.");
                continue;
            }
        match input.trim().to_uppercase().as_str() {
            "C" | "F" | "K" => break input.trim().to_uppercase(),
            _ => {
                println!("Please enter a valid temperature unit (C, F, or K).");
                continue;
            }
        }
    };
    println!("Enter the target temperature unit (C (Celsius), F (Fahrenheit), or K (Kelvin)).");
    let target_unit: String = loop {
        let mut input: String = String::new();
        if io::stdin().read_line(&mut input).is_err() {
            println!("Failed to read line.");
            continue;
        }
        match input.trim().to_uppercase().as_str() {
            "C" | "F" | "K" => break input.trim().to_uppercase(),
            _ => {
                println!("Please enter a valid temperature unit (C, F, or K).");
                continue;
            }
        }
    };
    println!("Enter the starting temperature value.");
    let start_value: f64 = loop {
        let mut input: String = String::new();
        if io::stdin().read_line(&mut input).is_err() {
            println!("Failed to read line.");
            continue;
        }
        match input.trim().parse::<f64>() {
            Ok(value) => break value,
            Err(_) => println!("Please enter a valid number."),
        }
    };

    let result: f64 = match (start_unit.as_str(), target_unit.as_str()) {
        ("C", "F") => c_to_f(start_value),
        ("F", "C") => f_to_c(start_value),
        ("C", "K") => c_to_k(start_value),
        ("K", "C") => k_to_c(start_value),
        ("F", "K") => f_to_k(start_value),
        ("K", "F") => k_to_f(start_value),
        _ => start_value,
    };
    let rounded: f64 = (result * 100.0).round() / 100.0;
    println!("Converted temperature {}{} -> {}{}", start_value, start_unit, rounded, target_unit);

}
