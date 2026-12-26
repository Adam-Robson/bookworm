# The Option enum

This section explores a case study of `Option`, which is
an enum defined by the standard library.

The `Option` type encodes the very common scenario in which
a value could be something, or it could be nothing.

**Important Note:**
Rust does not have nulls, but it does have an enum
that can encode the concept of a value being present
or absent. This enum is `Option<T>`, and it is defined
by the standard library as follows:

```rust
enum Option<T> {
    None,
    Some(T),
}
```

The `Option<T>` enum is so useful that it’s included
in the prelude. Its variants are also included
in the prelude: You can use `Some` and `None` directly
without the `Option::` prefix. The `Option<T>` enum
is a regular enum, and `Some(T)` and `None`
are variants of type `Option<T>`.

`<T>` means that the `Some` variant of the `Option`
enum can hold one piece of data of any type, and that
each concrete type that gets used in place of `T` makes
the overall `Option<T>` type a different type. Here are
some examples of using `Option` values to hold number
types and char types:

```rust
let some_number = Some(5);
let some_char = Some('e');

let absent_number: Option<i32> = None;
```

The type of some_number is `Option<i32>`. The type of
some_char is `Option<char>`.

If a value is specified inside the `Some` variant,
Rust can infer the type. For `absent_number`, Rust requires
us to annotate the overall `Option` type: looking at a `None`
value, the compiler can’t infer the type that `Some` variant
holds. Tell Rust `absent_number` is to be type
`Option<i32>`.

When we have a `Some` value, we know that a value is present,
and the value is held within the Some.

When we have a None value, in some sense it means the
same thing as null: We don’t have a valid value.

So, why is having `Option<T>` any better than having null?

Because `Option<T>` and `T` (where T can be any
type) are different types, the compiler won’t let us use
an `Option<T>` value as if it were definitely a valid value.
For example, this code won’t compile, because it’s trying
to add an `i8` to an `Option<i8>`:

```rust
 [This code does not compile!]
    let x: i8 = 5;
    let y: Option<i8> = Some(5);

    let sum = x + y;
```

If we run this code, we get an error message.

Rust doesn’t understand how to add an `i8` and an `Option<i8>`,
because they’re different types. For values of a type `i8` in Rust,
the compiler will ensure that we always have a valid value. We can
proceed confidently without having to check for null before using
that value.

In other words, you have to convert an `Option<T>` to a `T` before
you can perform `T` operations with it. This helps
catch one of the most common issues with `null`: assuming that
something isn’t `null` when it actually is.

In order to have a value that can possibly be null, you must
explicitly opt in by making the type of that value `Option<T>`.

How do you get the `T` value out of a `Some` variant when you
have a value of type `Option<T>` to use that value?

The `Option<T>` enum has a large number of methods that are useful;
check them out in its documentation. Becoming familiar with the methods on `Option<T>` will be extremely useful in your journey with Rust.

In general, in order to use an `Option<T>` value, you want to
have code that will handle each variant. You want some code that
will run only when you have a `Some(T)` value, and this code is
allowed to use the inner `T`. You want some other code to run
only if you have a `None` value, and that code doesn’t have a `T`
value available.
