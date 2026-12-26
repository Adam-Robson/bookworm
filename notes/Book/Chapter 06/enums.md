# Defining an Enum

With IP addresses there are two major standards: v4 and v6;
any IP address cannot be both at the same time, and we can
enumerate all possible variants for any given IP address.

An enum can only possibly be one of its variants.

We can express this concept by defining an IpAddress enumeration
and listing the possible kinds an IP address can be, V4 and
V6. These are the variants of the enum.

```rust
enum IPAddress {
    V4,
    V6,
};
```

## Enum Values

We can create instances of each of the two variants of
IPAddress like this:

```rust
    let four = IPAddress::V4;
    let six = IPAddress::V6;
```

Note that the variants of the enum are *namespaced* under
its identifier, and we use a double colon to separate the
two. This is useful because now both values `IPAddress::V4`
and `IPAddress::V6` are of the same type: `IPAddress`. We can
then, for instance, define a function that takes any `IPAddress`:

```rust
fn route(ip_kind: IPAddress) {}
```

We call this function with either variant:

```rust
route(IPAddress::V4);
route(IPAddress::V6);
```

Using enums has even more advantages.

The IP address enum doesn’t have a way
to store the actual IP address data.

It might be tempting to tackle this problem
with structs as shown in Listing 6-1.

```rust
// Listing 6-1: Storing the data and IpAddress
// variant of an IP address using a struct

enum IPAddress {
        V4,
        V6,
    }

    struct IpAddr {
        kind: IPAddress,
        address: String,
    }

    let home = IpAddr {
        kind: IPAddress::V4,
        address: String::from("127.0.0.1"),
    };

    let loopback = IpAddr {
        kind: IPAddress::V6,
        address: String::from("::1"),
    };
```

The struct `IpAddr` has two fields: a `kind` field
of type `IPAddress` - the previously defined enum -
and an `address` field of type `String`, and bundles
the kind & address values together, so the variant
is bound to the value.

But representing the concept using an enum is more
concise: Rather than an enum inside a struct,
put data directly into each enum variant. This new
definition of the `IpAddr` enum says that both `V4`
and `V6` variants will have associated String values:

```rust
enum IpAddr {
    V4(String),
    V6(String),
}

let home = IpAddr::V4(String::from("127.0.0.1"));

let loopback = IpAddr::V6(String::from("::1"));
```

Attach data to each variant of the `enum` directly,
and there will be no need for an extra struct,
with the name of each enum-defined variant that
we define also becoming a function that constructs
an instance of the enum.

`IpAddr::V4()` is a constructor function call that
takes a String argument and returns an instance
of the `IpAddr` type that we get automatically & the
constructor function is defined as a result of
defining the enum.

Enums handle the case where each variant of
the enum has different types and amounts of
data with ease:

```rust
    enum IpAddr {
        V4(u8, u8, u8, u8),
        V6(String),
    }

    let home = IpAddr::V4(127, 0, 0, 1);

    let loopback = IpAddr::V6(String::from("::1"));
```

Let’s look at how the standard library defines `IpAddr`.

It has the exact enum and variants that we’ve defined
and used but it embeds the address data inside the variants
in the form of two different structs, which are defined
differently for each variant:

```rust
struct Ipv4Addr {
    // --snip--
}

struct Ipv6Addr {
    // --snip--
}

enum IpAddr {
    V4(Ipv4Addr),
    V6(Ipv6Addr),
}
```

This illustrates that any kind of data can be put
inside an enum variant: strings, numeric types,
or structs, for example, or even another enum.

Note that even though the standard library
contains a definition for IpAddr, we can still
create and use our own definition without
conflict because we haven’t brought the standard
library’s definition into our scope. We’ll talk
more about bringing types into scope in Chapter 7.

Another example of an enum is in Listing 6-2.

```rust
// Listing 6-2: A Message enum whose variants each
// store different amounts and types of values
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}
```

This enum has four variants with different types:

1. **Quit:** Has no data associated with it at all
2. **Move:** Has named fields, like a struct does
3. **Write:** Includes a single String
4. **ChangeColor:** Includes three i32 values

Defining an enum with variants such as the ones
in Listing 6-2 is similar to defining different
kinds of struct definitions, except the enum doesn’t
use the struct keyword and all the variants are grouped
together under the Message type. The following structs
could hold the same data that the preceding
enum variants hold:

```rust
struct QuitMessage; // unit struct
struct MoveMessage {
    x: i32,
    y: i32,
}
struct WriteMessage(String); // tuple struct
struct ChangeColorMessage(i32, i32, i32); // tuple struct
```

But if we used the different structs, each of which
has its own type, we couldn’t as easily define a
function to take any of these kinds of messages as
we could with the Message enum defined in Listing 6-2,
which is a single type.

There is one more similarity between enums and structs:
> Just as we’re able to define methods on structs
> using impl, we’re also able to define methods on enums.
> Here’s a method named call that we could define on our
> Message enum:

```rust
impl Message {
    fn call(&self) {
        // method body would be defined here
    }
}

let m = Message::Write(String::from("hello"));
m.call();
```

The body of the method would use self to get the value
that we called the method on. In this example, we’ve
created a variable `m` that has the value
`Message::Write(String::from("hello"))`, and that
is what self will be in the body of the call method
when `m.call()` runs.

Let’s look at another enum in the standard library
that is very common and useful: Option.
