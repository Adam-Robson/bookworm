// ===================================================
// This is the main file for the Employee Directory project:
// src/main.rs

// It includes three functions in addition to the main function
// which provide a bare bones example of a Rust CLI program
// that takes a request to add an individual to a company from
// user input in the format "Add ___ to ___", and stores the
// company in a HasMap.

// This is an exercise in becoming familiar with data
// types, including the primitves & common collections,
// ownership, mutability, structs & related data, enums
// & pattern matching, packages, crates & modules, and
// control flow in Rust.
// ==================================================
use std::collections::HashMap;
use std::io::{self, Write};

/// Parse a formatted request string into a tuple
fn parse_request(req: &str) -> Option<(String, String)> {
    // remove the first word of the request
    let remaining_text = req.trim().strip_prefix("Add ")?;
    // destructure a tuple from .split_once()
    let (name, dept) = remaining_text.split_once(" to ")?;
    // use tuple assignment to trim the strings
    let (name, dept) = (name.trim(), dept.trim());
    // if either is empty return None
    if name.is_empty() || dept.is_empty() {
         return None;
    }
    // return Some() from the type Option<(String, String)>
    Some((name.to_string(), dept.to_string()))
}

/// Add an employee to the company
fn add_employee(company: &mut HashMap<String, Vec<String>>, name: String, dept: String) {
    // create an entry in the HashMap that also adds
    // the name to the department they are in
    company.entry(dept).or_default().push(name);
}

/// Print the company to the console after each request is received
fn print_company(company: &HashMap<String, Vec<String>>) {
    // create a mutable vector of just
    // the departments in the company
    let mut depts: Vec<&String> = company.keys().collect();
    // sort them, because HashMaps return entries
    // in an arbitrary order
    depts.sort();
    // cycle through the departments
    for d in depts {
        // create a mutable copy of the department
        // using index access on a clone of the company
        let mut people = company[d].clone();
        // sort the people so the order is known
        people.sort();
        // print them to the console in their department
        // showing the entire company
        println!("{d}: {}", people.join(", "));
    }
}

/// This runs each time the program itself is run
fn main() {
    // create an empty HashMap to represent a company
    let mut company: HashMap<String, Vec<String>> = HashMap::new();
    // print a message to the user instructing them to enter their request,
    // list the company, or quit the program
    println!("Type \"Add <name> to <department>\", \"List\", or \"Quit\".");
    // cycle through the following
    loop {
        // print an indicator
        print!("> ");
        // use the standard out process, flush it first, and then
        //
        io::stdout().flush().unwrap();
        // create a new string that is mutable
        // to hold the input of the user
        let mut input = String::new();
        // if the result of calling read_line on the user
        // input is equal to 0, then exit the program
        if io::stdin().read_line(&mut input).unwrap() == 0 {
            break; // end of input (Ctrl-D)
        }
        // otherwise trim the input
        let input = input.trim();
        // use match to provide alternatives for
        // what the program will do based on what
        // it finds in the input string
        match input {
            // if its Quit, then exit
            "Quit" => break,
            // if it is List then use a reference to the
            // company so that company stays usable afterward
            // and print it
            "List" => print_company(&company),
            // otherwise call parse request on the input
            _ => match parse_request(input) {
                // return Some() from the Option
                // returned from parse_input
                Some((name, dept)) => {
                    // Communicate to the user
                    println!("Added {name} to {dept}.");
                    // add the employee
                    add_employee(&mut company, name, dept);
                }
                // otherwise communicate to the user
                None => println!("Sorry, I didn't understand that."),
            },
        }
    }
}
