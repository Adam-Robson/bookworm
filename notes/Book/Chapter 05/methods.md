# Methods

Methods are similar to function in that they are declared with the fn keyword
and a name, they can have parameters, a return value, and they can
be called to run expressions stated within them. Methods however are
defined within the context of a struct, enum, or trait object and their
first parameter is always `self` which represents the instance of the
struct the method is being called on.

## Method Syntax

The keyword used to define the method on a struct is `impl` (implementation block).
Everything within this impl block will be associated with the Rectangle type.

In the signature for area, we use &self instead of rectangle: &Rectangle. The &self is actually
short for self: &Self. Within an impl block, the type Self is an alias for the type that the impl
block is for. Methods must have a parameter named self of type Self for their first parameter, so

```rust

#[derive(Debug)]

struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }
}

fn main() {
    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };
    println!(
        "The area of the rectangle is {} square pixels.",
        rect1.area()
    );
}
```

Methods can take ownership of self, borrow self immutably, as we’ve done here,
or borrow self mutably, just as they can any other parameter.

We chose &self here for the same reason we used &Rectangle in the function
version: We don’t want to take ownership, and we just want to read the data
in the struct, not write to it.

If we wanted to change the instance that we’ve called the method on as part
of what the method does, we’d use &mut self as the first parameter.

Having a method that takes ownership of the instance by using just self as the
first parameter is rare.

We can use a field within a method of the same name for any purpose. In main,
when we follow rect1.width with parentheses, Rust knows we mean the method width.

When we don’t use parentheses, Rust knows we mean the field width.

Often, but not always, when we give a method the same name as a field we want
it to only return the value in the field and do nothing else. Methods like this
are called getters, and Rust does not implement them automatically for struct
fields as some other languages do. Getters are useful because you can make the
field private but the method public and thus enable read-only access to that field
as part of the type’s public API.

We will discuss what public and private are and how to designate a field or
method as public or private in Chapter 7.

## Associated Functions

All functions defined within an impl block are called associated functions
because they’re associated with the type named after the impl. We can
define associated functions as functions that don’t have self as their
first parameter (and thus are not methods) because they don’t need an
instance of the type to work with. We’ve already used one function like
this: the String::from function that’s defined on the String type.

Associated functions that aren’t methods are often used for constructors
that will return a new instance of the struct. These are often called
new, but new isn’t a special name and isn’t built into the language. For
example, we could choose to provide an associated function named square that
would have one dimension parameter and use that as both width and height,
thus making it easier to create a square Rectangle rather than having to
specify the same value twice.
