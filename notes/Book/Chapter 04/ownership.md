# What is Ownership?

*Ownership* is a set of rules that govern how a Rust program manages memory.

All programs have to manage the way they use a computer's memory while they are running.

Both the stack and heap are parts of memory available to a program for use at runtime.

They are structured differently, though, so storing data in one versus the other will affect
how a a program executes.

The stack is LIFO (Last in first out). The heap is less organized, allocating an amount
of space for a requests data, and returning its address so it cna be referenced.

Data with an unknown size at compile time, or a size that might change must be
stored on the heap.

When a function is called from a program, the values passed into the function
(including, potentially, pointers to data on the heap) and the functions local variables
get pushed on to the stack.

When that function is over, the values are then popped off the stack.

## Rules of Ownership

1. Each value in Rust has a variable that is called its owner.
2. There can only be one owner at a time.
3. When the owner goes out of scope, the value will be dropped.

## Variable scope

A scope is the range within a program for which an item is valid.

A visualization:

```rust

{ // s is not valid here, since it has not been declared
    let s = "hello"  // s is valid from this point on
    // perform calculations with s
} // this scope is now over and s is no longer valid
```

## The String Type

The primitive types in Rust are:

1. of a known size,
2. can be stored on, and popped off, the stack when their scope is over,
3. can be quickly and trivially copied to make a new independent instance
   if another part of the program needs to use the same value in an
   different scope

Because string literals are immutable, and not every string value will be known to us at compile time,
Rust contains the String type.

This type manages data allocated on the heap and as such is able to store an amount of text that is
unknown at compile time.

```rust
let mut name = String;:from("Jackie");
```

The String type **can** be mutated.

## Memory & Allocation

Because the data for a String is mutable **and** unknown at compile time:

1. the memory must be requested from the memory allocator at runtime, and
2. we need a way of returning this memory to the allocator when we are done with the String.

The first part is done when we call `String::from()`, but the second part is handled by Rust
automatically when it returns the memory for the value being used, as soon as the variable
goes out of scope.

This has profound implications for the way Rust programs are written.

## Variables and Data Interaction with Move

```rust
let s1 = String::from("hello");
let s2 = s1;
```

The code example above will be our reference point for this section.

With primitives the code above would not present an issue, as they can be trivially
copied. With the String type, however, a trivial copy is not what happens.

Instead, the value's pointer, length and capacity are copied, Rust calls the drop function
on the original variable and it is then invalidated, and the new variable holds the address,
length and capacity for that piece of data.

The inverse of this is true for the relationship between scoping, ownership, and memory
being freed via the drop function as well. When you assign a completely new value to an
existing variable, Rust will call drop and free the original value’s memory immediately.

## Variables and Data Interaction with Clone

If we do want to fully copy the original data into our new variable, Rust offers the
`.clone()` method.

## Stack-only Data: Copy

Primitive types like integers have a known size at compile time and are stored entirely on the stack,
so copies of the actual values are quick to make. If a type implements the `Copy` trait, variables
that use it do not move, but rather are trivially copied, making them still valid after assignment
to another variable.

## Ownership & Functions

The mechanics of passing a value to a function are similar to those when assigning a value to a variable.
Passing a value to a function will move or copy just as assignment does.

```rust
fn main() {
    let s = String::from("hello");  // s comes into scope

    takes_ownership(s);             // s's value moves into the function...
                                    // ... and so is no longer valid here

    let x = 5;                      // x comes into scope

    makes_copy(x);                  // Because i32 implements the Copy trait,
                                    // x does NOT move into the function,
                                    // so it's okay to use x afterward.

} // Here, x goes out of scope, then s. However, because s's value was moved,
  // nothing special happens.

fn takes_ownership(some_string: String) { // some_string comes into scope
    println!("{some_string}");
} // Here, some_string goes out of scope and `drop` is called. The backing
  // memory is freed.

fn makes_copy(some_integer: i32) { // some_integer comes into scope
    println!("{some_integer}");
} // Here, some_integer goes out of scope. Nothing special happens.
```

## Return Values and Scope

Returning a value can also transfer ownership.

```rust
fn main() {
    let s1 = gives_ownership();        // gives_ownership moves its return
                                       // value into s1

    let s2 = String::from("hello");    // s2 comes into scope

    let s3 = takes_and_gives_back(s2); // s2 is moved into
                                       // takes_and_gives_back, which also
                                       // moves its return value into s3
} // Here, s3 goes out of scope and is dropped. s2 was moved, so nothing
  // happens. s1 goes out of scope and is dropped.

fn gives_ownership() -> String {       // gives_ownership will move its
                                       // return value into the function
                                       // that calls it

    let some_string = String::from("yours"); // some_string comes into scope

    some_string                        // some_string is returned and
                                       // moves out to the calling
                                       // function
}

// This function takes a String and returns a String.
fn takes_and_gives_back(a_string: String) -> String {
    // a_string comes into
    // scope

    a_string  // a_string is returned and moves out to the calling function
}

```

The ownership of a variable follows the same pattern every time: Assigning a value
to another variable moves it. When a variable that includes data on the heap goes
out of scope, the value will be cleaned up by drop unless ownership of the data
has been moved to another variable.
