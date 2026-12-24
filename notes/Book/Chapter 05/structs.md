# Structs

## Defining and Instantiating Structs

Each struct you define is its own type.

In a struct each piece of data is named so it’s clear what the values mean.

Adding these names means that structs are more flexible than tuples:

You don’t have to rely on the order of the data to specify or access
the values of an instance.

To define a struct, enter the keyword `struct` and name it, followed by a
bracket for defining the fields. Listing 5-1 shows a struct that stores
information about a user account.

```rust
struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}
```

After defining the struct we can create an instance by specifying the name of
the struct and then defining the values for its fields inside the brackets.
The fields are not required to be in a specific order, and the shorthand
syntax for defining fields that are the default value is much like the
spread operator in JavaScript. In other words, a struct definition is
like a general template for the type, and instances fill in that
template with particular data to create values of the type.

```rust
fn main() {
    let user1 = User {
        active: true,
        username: String::from("someusername123"),
        email: String::from("someone@example.com"),
        sign_in_count: 1,
    };
}
```

Use dot notation to access specific fields in a struct, and **if** the
struct is mutable, we can also change values by using the dot notation
and assigning into a particular field.

```rust
fn main() {
    let mut user1 = User {
        active: true,
        username: String::from("someusername123"),
        email: String::from("someone@example.com"),
        sign_in_count: 1,
    };

    user1.email = String::from("anotheremail@example.com");
}
```

Rust does not allow certain fields to be marked as mutable.

```rust
fn build_user(email: String, username: String) -> User {
    User {
        active: true,
        username: username,
        email: email,
        sign_in_count: 1,
    }
}
```

## The Field INit Shorthand

When parameter names and the struct field names are exactly the
same we can use the field init shorthand syntax to rewrite build_user
so that it behaves exactly the same but doesn’t have the repetition
of username and email.

```rust
fn build_user(email: String, username: String) -> User {
    User {
        active: true,
        username,
        email,
        sign_in_count: 1,
    }
}
```

## Creating Instances with Struct Update Syntax

It’s often useful to create a new instance of a struct that includes
most of the values from another instance of the same type, but changes
some of them. You can do this using struct update syntax. Using struct
update syntax, `..` specifies that the remaining fields not explicitly
set should have the same value as the fields in the given instance.

```rust
fn main() {
    // --snip--

    let user2 = User {
        email: String::from("another@example.com"),
        ..user1
    };
}
```

The `..user1` must come last to specify that any remaining fields
should get their values from the corresponding fields in user1, but
we can choose to specify values for as many fields as we want in any order,
regardless of the order of the fields in the struct’s definition.

> Note that the struct update syntax uses `=` like an assignment;
this is because it **moves the data**, just as we saw in the “Variables
and Data Interacting with Move” section. In this example, we can no
longer use user1 after creating user2 because the String in the
username field of user1 was moved into user2. If we had given
user2 new String values for both email and username, and thus
only used the active and sign_in_count values from user1,
then user1 would still be valid after creating user2. Both active
and sign_in_count are types that implement the Copy trait, so the
behavior we discussed in the “Stack-Only Data: Copy” section would
apply. We can also still use user1.email in this example, because
its value was not moved out of user1.

## Creating Different Types with Tuple Structs

Rust supports structs that look similar to tuples called Tuple Structs.
Tuple Structs do not have names associated with their fields. They are
useful when you want to give the whole tuple a name but using each
field would be verbose or redunadant.

Here we define and use two tuple structs named Color and Point:

```rust
struct Color(i32, i32, i32);
struct Point(i32, i32, i32);

fn main() {
    let black = Color(0, 0, 0);
    let origin = Point(0, 0, 0);
}
```

Tuple struct instances are similar to tuples in that you can
destructure them into their individual pieces, and you can use
a . followed by the index to access an individual value. But tuple structs
are their own type. Unlike tuples, tuple structs require you to
name the type of the struct when you destructure them.
For example, we would write `let Point(x, y, z) = origin;`
to destructure the values in the origin point into variables
named x, y, and z.

## Defining Unit-Like Structs

Here’s an example of declaring and instantiating a unit struct
named AlwaysEqual:

```rust
struct AlwaysEqual;

fn main() {
    let subject = AlwaysEqual;
}
```

To define AlwaysEqual, we use the struct keyword, the name we
want, and then a semicolon. No need for curly brackets or
parentheses! Then, we can get an instance of AlwaysEqual
in the subject variable in a similar way: using the name we
defined, without any curly brackets or parentheses. Imagine
that later we’ll implement behavior for this type such that
every instance of AlwaysEqual is always equal to every
instance of any other type, perhaps to have a known result
or testing purposes. We wouldn’t need any data to implement
that behavior!

## Ownership of Struct Data

In the User struct definition we used the owned String type
rather than the &str string slice type. This is a deliberate
choice because we want each instance of this struct to own
all of its data and for that data to be valid for as long
as the entire struct is valid.

It’s also possible for structs to store references to
data owned by something else, but to do so requires the
use of lifetimes, a Rust feature that we’ll discuss in
Chapter 10.
