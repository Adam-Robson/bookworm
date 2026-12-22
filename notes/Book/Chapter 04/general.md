# general

Safety is the Absence of Undefined Behavior

Memory is the space where data is stored during the execution of a program.

**Variables live in the stack.**

A `frame` is a mapping of variables to values in a single scope.

```rust
fn main() {
    let n = 5;
    let y = plus_one(n);
    println!("The value of y is: {y}");
}

fn plus_one(x: i32) -> i32 {
    x + 1
}
```

**Boxes Live on the Heap.**

To transfer data without copying it, Rust uses pointers.

A pointer is a value that describes a location in memory.

## Rules of References

1. At any given time, for a particular piece of data, you can have either one
   mutable reference or any number of immutable references.
2. References must always be valid.
