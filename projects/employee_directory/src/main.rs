/*
===================================================
This is the main file for the Employee Directory project:
src/main.rs

It includes three functions in addition to the main function
which provide a bare bones example of a Rust CLI program
that takes a request to add an individual to a company from
user input in the format "Add ___ to ___", and stores the
company in a HashMap.

This is an exercise in becoming familiar with Rust concepts,
including:
- data types (primitives, & common collections),
- ownership,
- mutability,
- structs & related data,
- enums,
- pattern matching,
- packages,
- modules,
- crates,
- control flow.
===================================================
*/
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

/// Print the company to the console when List is entered
fn print_company(company: &HashMap<String, Vec<String>>) {
    // create a mutable vector of just
    // the departments in the company
    let mut depts: Vec<&String> = company.keys().collect();
    // sort them, because HashMaps return entries
    // in an arbitrary order
    depts.sort();
    // cycle through the departments
    for d in depts {
        // create a mutable vector of references to the people
        // in the department by iterating and collecting the references
        let mut department: Vec<&str> = company[d].iter().map(String::as_str).collect();
        // sort the department alphabetically
        department.sort();
        // print the department only to the console
        println!("{d}: {}", department.join(", "));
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
        // call the print! macro to display the prompt
        print!("> ");
        // and then flush standard out so the prompt appears
        // instead of staying in the buffer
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
