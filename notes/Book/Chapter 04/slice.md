# The Slice Type

Slices let you reference a contiguous sequence of elements in a collection.

A slice is a kind of *reference*, so it does not have ownership.

A string slice is a reference to a contiguous sequence of the elements of a `String`,
and it looks like this:

```rust
let s = String::from("hello world");

let hello = &s[0..5];
let world = &s[6..11];
```

Rather than a reference to the entire `String`, hello is a reference to a portion of
the String, specified in the extra [0..5] bit. We create slices using a range within
square brackets by specifying [starting_index..ending_index], where starting_index
is the first position in the slice and ending_index is one more than the last
position in the slice. Internally, the slice data structure stores the starting
position and the length of the slice, which corresponds to ending_index minus
starting_index. So, in the case of let world = &s[6..11];, world would be a slice
that contains a pointer to the byte at index 6 of s with a length value of 5.

With Rust’s .. range syntax, if you want to start at index 0, you can drop the value
before the two periods. In other words, these are equal:

```rust
let s = String::from("hello");

let slice = &s[0..2];
let slice = &s[..2];

// and these are also equal

let s = String::from("hello");

let len = s.len();

let slice = &s[3..len];
let slice = &s[3..];

// as well as these

let s = String::from("hello");

let len = s.len();

let slice = &s[0..len];
let slice = &s[..];
```

With all this information in mind, let’s rewrite first_word to return a slice.

The type that signifies “string slice” is written as &str:

```rust
fn first_word(s: &String) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }

    &s[..]
}
```

We get the index for the end of the word by looking for the first occurrence
of a space. When we find a space, we return a string slice using the start
of the string and the index of the space as the starting and ending indices.

Now when we call first_word, we get back a single value that is tied to the
underlying data. The value is made up of a reference to the starting point
of the slice and the number of elements in the slice.

## String Literals as Slices

Recall that we talked about string literals being stored inside the binary.

Now that we know about slices, we can properly understand string literals:

```rust
let s = "Hello, world!";
```

The type of s here is &str: It’s a slice pointing to that specific point
of the binary. This is also why string literals are immutable; &str is an
immutable reference.

## String Slices as Parameters

Knowing that you can take slices of literals and String values leads us to
one more improvement on first_word, and that’s its signature:

```rust
fn first_word(s: &String) -> &str {}
```

A more experienced Rustacean would write the signature shown in Listing 4-9
instead because it allows us to use the same function on both &String
values and &str values.

```rust
fn first_word(s: &str) -> &str {}
```

If we have a string slice, we can pass that directly. If we have a String,
we can pass a slice of the String or a reference to the String. This
flexibility takes advantage of deref coercions, a feature we will cover
in the “Using Deref Coercions in Functions and Methods” section of Chapter 15.

Defining a function to take a string slice instead of a reference to a
String makes our API more general and useful without losing any functionality:

```rust
fn main() {
    let my_string = String::from("hello world");

    // `first_word` works on slices of `String`s, whether partial or whole.
    let word = first_word(&my_string[0..6]);
    let word = first_word(&my_string[..]);
    // `first_word` also works on references to `String`s, which are equivalent
    // to whole slices of `String`s.
    let word = first_word(&my_string);

    let my_string_literal = "hello world";

    // `first_word` works on slices of string literals, whether partial or
    // whole.
    let word = first_word(&my_string_literal[0..6]);
    let word = first_word(&my_string_literal[..]);

    // Because string literals *are* string slices already,
    // this works too, without the slice syntax!
    let word = first_word(my_string_literal);
}
```

## Other Slices

String slices, as you might imagine, are specific to strings. But there’s a
more general slice type too. Consider this array:

```rust
let a = [1, 2, 3, 4, 5];
```

Just as we might want to refer to part of a string, we might want to refer
to part of an array. We’d do so like this:

```rust
let a = [1, 2, 3, 4, 5];

let slice = &a[1..3];

assert_eq!(slice, &[2, 3]);
```

This slice has the type &[i32]. It works the same way as string slices do,
by storing a reference to the first element and a length.
