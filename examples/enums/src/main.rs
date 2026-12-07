// The Option Enum

// The Option Enum is defined by the standard library
// and is used to represent a value that can either
// be present (Some) or absent (None).

enum Option<T> {
    None,
    Some(T),
}

fn options() {
    let some_number = Some(1);
    let some_char = Some('a');
    let no_number: Option<i32> = None;
}

// some_number is of type Option<i32> and contains Some(1)
// some_char is of type Option<char> and contains Some('a')
// no_number is of type Option<i32> and contains None

// We must explicitly type the None variant when
// initializing a variable with None, since the compiler
// cannot infer the type of a None value.

// In other words, you have to convert an Option<T> to a T before
// you can perform T operations with it. Generally, this helps
// catch one of the most common issues with null: assuming
// that something isn’t null when it actually is.

// Match

enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter,
}

fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter => 25,
    }
}


// First, we list the match keyword followed by an expression,
// which in this case is the value coin. This seems very similar
// to a conditional expression used with if, but there’s a big
// difference: With if, the condition needs to evaluate to a
// Boolean value, but here it can be any type. The type of coin
// in this example is the Coin enum that we defined on the first line.

// Next are the match arms. An arm has two parts: a pattern and some
// code. The first arm here has a pattern that is the value Coin::Penny
// and then the => operator that separates the pattern and the code to run.
// The code in this case is just the value 1. Each arm is separated from the
// next with a comma.

// When the match expression executes, it compares the resultant value against
// the pattern of each arm, in order. If a pattern matches the value, the code
// associated with that pattern is executed. If that pattern doesn’t match the
// value, execution continues to the next arm, much as in a coin-sorting machine.
// We can have as many arms as we need: In Listing 6-3, our match has four arms.

// The code associated with each arm is an expression, and the resultant value
// of the expression in the matching arm is the value that gets returned for the
// entire match expression.

// Another useful feature of match arms is that they can bind to the parts of the
// values that match the pattern. This is how we can extract values out of enum
// variants.


#[derive(Debug)] // so we can inspect the state in a minute
enum UsState {
    Alabama,
    Alaska,
    // --snip--
}

enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}

//In the match expression for this code, we add a variable called state to the
// pattern that matches values of the variant Coin::Quarter. When a Coin::Quarter
// matches, the state variable will bind to the value of that quarter’s state. Then,
// we can use state in the code for that arm, like so:

fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(state) => {
            println!("State quarter from {state:?}!");
            25
        }
    }
}

// The Option<T> match Pattern
// In the previous section, we wanted to get the inner T
// value out of the Some case when using Option<T>; we
// can also handle Option<T> using match, as we did with
// the Coin enum!

// Instead of comparing coins, we’ll compare the variants
// of Option<T>, but the way the match expression works
// remains the same. Let’s say we want to write a function
// that takes an Option<i32> and, if there’s a value inside,
// adds 1 to that value. If there isn’t a value inside,
// the function should return the None value and not
// attempt to perform any operations.

// This function is very easy to write, thanks to match.

fn plus_one(x: Option<i32>) -> Option<i32> {
    match x {
        None => None,
        Some(i) => Some(i + 1),
    }
}

let five = Some(5);
let six = plus_one(five);
let none = plus_one(None);


