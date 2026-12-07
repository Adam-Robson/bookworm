# Bookworm

This repository is a place to document my progress learning the Rust Programming Language.

It is a single, centralized place to store notes, lessons, snippets, scripts,
projects, and other artifacts collected or generated during my experience. If you
find something helpful, feel free to copy and alter it.

## Notes to self

While going through this material, remember to take your time when attempting to
reason about the concepts, since this is a chance to create for yourself
a sound and solid bedrock on which later ideas and thoughts will be built. Stand
them on something that gives them a chance.

## Hand-rolled syllabus for working through the Book

## Phase I - Foundations

This phase teaches the basic syntax of Rust, as well as the concept of **ownership**.
Focus the majority of the energy on Chapter 4 in this phase as there is plenty that
is common to other programming languages, however ownership is a particular feature
of Rust that is fundamental to learning it.

| Week | Chapter             | Rustlings           | Lab                             |
|------|---------------------|---------------------|---------------------------------|
| 1    | 1. Getting Started, | intro, variables,   | A temperature converter that    |
|      | 2. Guessing Game;   | functions, if,      | reads a number and a unit from  |
|      | 3. Common           | primitives          | stdin                           |
|      |    Programming      |                     |                                 |
|      |    Concepts         |                     |                                 |
|------|---------------------|---------------------|---------------------------------|
| 2    | 4. Ownership        | vecs, move_semantics| Write five functions that take  |
|      |                     |                     | `String`, `&String`,            |
|      |                     |                     | `&mut String`, and `&str`, and  |
|      |                     |                     | predict which calls compile     |
|      |                     |                     | before running them             |
|------|---------------------|---------------------|---------------------------------|
| 3    | 5. Using Structs    | structs             | A `Rectangle`-style struct of   |
|      |                     |                     | your own, such as a `Unit` with |
|      |                     |                     | rent and square footage, with   |
|      |                     |                     | methods                         |
|------|---------------------|---------------------|---------------------------------|
| 4    | 6. Enums, Pattern   | enums, then quiz    | Model a lease status as an      |
|      |    Matching         |                     | enum with data in each variant, |
|      |                     |                     | and handle every case with      |
|      |                     |                     | `match`                         |
|------|---------------------|---------------------|---------------------------------|

Before proceeding to the next phase, take your time to internalize these concepts
along with any related or interconnected:

1. **Ownership.** Each value has one and only one owner, and the value is dropped when the
   owner goes out of scope.
2. **Move vs. copy.** Assigning a `String` moves it, so the old variable becomes unusable;
   assigning an `i32` copies it, because simple fixed-size types implement `Copy`.
3. **Borrowing rules.** At any moment you can have many shared references (`&T`) or exactly
   one mutable reference (`&mut T`), never both.
4. **`Option<T>`.** Rust has no `null`. A value that might be missing is an `Option`, and
   the compiler demands that you handle the `None` case.

> Checkpoint: Finish the Ownership Inventory quizzes that follow Chapter 6.

## Phase II - Organization & Failure

This phase covers how Rust programs are structured, how errors are values not exceptions,
and how Rust achieves a similar abstraction to that of interfaces in TypeScript.

| Week | Chapter              | Rustlings           | Lab                             |
|------|----------------------|---------------------|---------------------------------|
| 5    | 7. Packages, Crates, | modules, strings,   | Split Phase I lab into a library|
|      |    Modules,          | hashmaps            | crate (`lib.rs`) with modules,  |
|      | 8. Common            |                     | plus a `main.rs` that uses it   |
|      |    Collections       |                     |                                 |
|------|----------------------|---------------------|---------------------------------|
| 6    | 9. Error Handling    | options,            | A CSV line parser that returns  |
|      |                      | error_handling, quiz| `Result<Record, ParseError>`    |
|      |                      |                     | with your own error enum, and   |
|      |                      |                     | uses `?` to pass errors up      |
|------|----------------------|---------------------|---------------------------------|
| 7    | 10. Generics, Traits,| generics, traits,   | Define a `Summary`-style trait  |
|      |     Lifetimes        | lifetimes           | of your own and implement it for|
|      |                      |                     | two structs                     |
|      |                      |                     |                                 |
|      |                      |                     |                                 |
|------|--------------------- |---------------------|---------------------------------|
| 8    | 11. Automated Tests  | tests               | Unit tests for the CSV parser,  |
|      |                      |                     | and then an integration test    |
|      |                      |                     |                                 |
|      |                      |                     |                                 |
|------|----------------------|---------------------|---------------------------------|

Before proceeding to the next phase, take your time to internalize these concepts
along with any related or interconnected:

1. **`Result<T, E>` and `?`:** errors are ordinary return values. The `?` operator returns
   early with the error if there is one, which replaces most `try/catch` style source code.
2. **`panic!` vs. `Result`:** panic is for bugs that should never happen; `Result` is for
   failures a caller can reasonably handle, such as a missing file.
3. **Traits:** a trait is a set of methods a type promises to provide, similar to a
   TypeScript interface. Generics with trait bounds (`T: Display`) let one function work
   over many types.
4. **Lifetimes:** a lifetime annotation does not change how long anything lives. It tells
   the compiler how the lifetimes of input references relate to the output reference, so
   it can prove the output never outlives its source.
5. **SOLID connection:** traits are Rust's main tool for the interface-segregation and
   dependency-inversion principles. Prefer small traits and have functions accept
   `impl Trait` rather than concrete types.

> Checkpoint:  the CSV parser compiles with no Clippy warnings and its tests pass
> with `cargo test`.

## Phase III - Program

This phase ties everything together in `minigrep`, a small `grep` clone, then
makes it idiomatic with iterators and closures.

| Week | Chapter              | Rustlings           | Lab                             |
|------|----------------------|---------------------|---------------------------------|
| 9    | 12. An I/O Project:  | none                | After the chapter, add a --count|
|      |     Build a CLI      |                     | flag.                           |
|      |     Program          |                     |                                 |
|------|----------------------|---------------------|---------------------------------|
| 10   | 13. Iterators and    | iterators and       | Rewrite every `for` loop in     |
|      |                      |                     | `minigrep` and your CSV parser  |
|      |                      |                     | as iterator chains (`filter`,   |
|      |                      |                     | `map`, `collect`)               |
|------|----------------------|---------------------|---------------------------------|
| 11   | 14. More about Cargo | clippy,             | Turn `minigrep` and the CSV     |
|      |     and Crates.io    | conversations       | parser into one Cargo workspace |
|      |                      |                     | with two members                |
|------|--------------------- |---------------------|---------------------------------|

Before proceeding to the next phase, take your time to internalize these concepts
along with any related or interconnected:

1. **Separating `main` from logic:** `main.rs` should only parse arguments and report errors;
   everything testable lives in `lib.rs`. This is the Book's version of
   single-responsibility.
2. **Closures:** a closure can capture variables from its surroundings by reference, by
   mutable reference, or by value (`move`). The traits `Fn`, `FnMut`, and `FnOnce` describe
   which.
3. **Iterators are lazy:** nothing runs until a consuming method such as `collect` or `sum`
   is called. Chapter 13.4 shows they compile to code as fast as a hand-written loop.

> Checkpoint: `minigrep` searches a 10,000-line file, reads a case-insensitive option from
> an environment variable, and writes errors to stderr, as Chapter 12 describes.

## Phase IV - Memory and concurrency

This phase covers the cases where single ownership is not enough, and shows how the same
rules make threads and async code safe.

| Week | Chapter              | Rustlings           | Lab                             |
|------|----------------------|---------------------|---------------------------------|
|  12  | 15. Smart Pointers   | smart_pointers      | A tree of properties and units  |
|      |                      |                     | where each child can see its    |
|      |                      |                     | parent, using `Rc` and `Weak`   |
|  13  | 16. Fearless         | threads             | Count lines across several files|
|      |     Concurrency      |                     | in parallel, first with channels|
|      |                      |                     | `Arc<Mutex<_>>`.                |
| 14-15| 17. Async, Await,    | (none yet)          | Fetch several URLs concurrently |
|      |     Futures, and     |                     | and print each response size as |
|      |     Streams          |                     | it arrives                      |

Before proceeding to the next phase, take your time to internalize these concepts
along with any related or interconnected:

1. **`Box<T>`.** Puts a value on the heap with one owner. It is needed for recursive types,
   such as a linked list, whose size is otherwise unknown.
2. **`Rc<T>` and `Arc<T>`.** Allow several owners by counting references. `Rc` is for one
   thread; `Arc` is the thread-safe version.
3. **`RefCell<T>` and `Mutex<T>`.** Allow mutation through a shared reference by checking
   the borrowing rules at run time instead of compile time.
4. **`Send` and `Sync`.** Marker traits that tell the compiler whether a type can move to,
   or be shared between, threads. This is how data races become compile errors.
5. **Async.** An `async fn` returns a future that does nothing until awaited. Unlike JavaScript,
   Rust ships no built-in runtime; a crate such as Tokio runs the futures. Chapter 17 is
   newer than the rest of the Book, so expect it to feel denser.

> Checkpoint: explain in a short note in your repo when you would pick threads over async
> for a task, with one example of each.

## Phase V - Abstraction and advanced features

This phase finishes the Book: dynamic dispatch with trait objects, the full pattern syntax,
the advanced features you will mostly read rather than write, and a multithreaded web server.

| Week | Chapter             | Rustlings             |  Lab                          |
|------|---------------------|-----------------------|-------------------------------|
| 16   | 18. Object-Oriented | review any topic you  | Rewrite the lease-status enum |
|      | Programming Features| found challenging     | from Phase I as a state       |
|      | 19. Patterns &      |                       | pattern with `Box<dyn State>` |
|      | Matching            |                       |                               |
|      |                     |                       |                               |
| 17   | 20. Advanced        | macros                |  write one `macro_rules!`     |
|      | Features            |                       | repetition from the code      |
|      |                     |                       |                               |
| 18   | 21. Final Project   | finish any remaining  | Multithreaded Web Server      |
|      |                     | execises              |                               |
|------|---------------------|-----------------------|-------------------------------|

Before proceeding to the next phase, take your time to internalize these concepts
along with any related or interconnected:

1. **Trait objects vs. generics:** `Box<dyn Trait>` decides which method to call at run time
   and allows mixed types in one collection; generics decide at compile time and are faster.
   Use generics by default and trait objects when you need a mixed collection.
2. **Rust is not class-based:** there is no inheritance. You compose behavior from structs
   plus traits, which is close to the composition-over-inheritance style SOLID encourages.
3. **`unsafe`:** it does not turn off the borrow checker. It unlocks five specific abilities,
   such as dereferencing raw pointers, and makes you responsible for upholding the rules there.

> Checkpoint: all Rustlings exercises pass, and your web server handles requests
> on a thread pool and shuts down cleanly.

