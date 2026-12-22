# References & Borrowing

A **reference** is like a *pointer* in that it’s an address we can follow to access
data stored at an address; that data is owned by some other variable. Unlike a pointer,
a reference is guaranteed to point to a valid value of a particular type for the life
of that reference.

Here is how you would define and use a `calculate_length` function that has a reference
to an object as a parameter instead of taking ownership of the value:

```rust
fn main() {
    let s1 = String::from("hello");

    let len = calculate_length(&s1);

    println!("The length of '{s1}' is {len}.");
}

fn calculate_length(s: &String) -> usize {
    s.len()
}
```

The opposite of referencing by using `&` is `dereferencing`, which is accomplished with
the dereference operator, `*`.

Just as variables are immutable by default, so are references. We’re not allowed to
modify something we have a reference to.

## Mutable References

```rust
fn main() {
    let mut s = String::from("hello");

    change(&mut s);
}

fn change(some_string: &mut String) {
    some_string.push_str(", world");
}
```

First, we change `s` to be `mut`. Then, we create a mutable reference with `&mut s` where
we call the change function and update the function signature to accept a mutable reference
with `some_string: &mut String`.

This makes it very clear that the change function will mutate the value it borrows.

Mutable references have **one big restriction**: If you have a mutable reference to a value
you can have no other references to that value.

The restriction preventing multiple mutable references to the same data at the
same time allows for mutation but in a very controlled fashion.

The benefit of having this restriction is that Rust can prevent data races at compile time.

A data race is similar to a race condition and happens when two or more pointers access the
same data at the same time, at least one of the pointers is being used to write to the data,
and there’s no mechanism being used to synchronize access to the data.

Data races cause undefined behavior and can be difficult to diagnose and fix
when you’re trying to track them down at runtime; Rust prevents this problem by
refusing to compile code with data races!

We cannot have a mutable reference while we have an immutable one to the same value.

Multiple immutable references are allowed because no one who is just reading the data
has the ability to affect anyone else’s reading of the data.

Note that a reference’s scope starts from where it is introduced and continues through
the last time that reference is used. For instance, this code will compile because the
last usage of the immutable references is in the println!, before the mutable reference
is introduced:

```rust
let mut s = String::from("hello");

let r1 = &s; // no problem
let r2 = &s; // no problem
println!("{r1} and {r2}");
// Variables r1 and r2 will not be used after this point.

let r3 = &mut s; // no problem
println!("{r3}");
```

The scopes of the immutable references r1 and r2 end after the println! where
they are last used, which is before the mutable reference r3 is created. These
scopes don’t overlap, so this code is allowed: The compiler can tell that the
reference is no longer being used at a point before the end of the scope.

## The Rules of References

1. At any given time, you can have either one mutable reference or any number of immutable references.
2. References must always be valid.
