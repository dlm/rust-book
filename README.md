# Rust book

This folder contains code samples from working though Steve Klabnik and Carlos
Nichols [ The rust Programming Language (2nd
edition)](https://doc.rust-lang.org/book/).


## Chapter 1, 2, 3

Contains pretty "simple" ideas with nothing particularly interesting to
summarize.

## Chapter 4

This chapter introduces the concept of ownership.  This is the basic tool that
allows the compiler based checking for memory safety.

### 4.1 What is ownership

The section starts by discussing a few background ideas such as the String type
and stack and heap allocation and the scoping rules of rust. One thing that it
doesn't touch on that, to me, seems interesting, is that the scope of a
variable ends on the last use of the variable, not at the end of the block. (I
explored the ramifications of this in section 4.2, and think it could make for
a blog topic.) It goes on to work though some of the more basic concepts of
ownership in particular how ownership is managed with function calls.

### 4.2 References and Borrowing

This section introduces references.  From what I can tell, so far, these are
essentially the same thing as constant references in c++ (with mutable
references being the same thing as c++ references).

It talks about what causes race conditions. Authors say that these occur when
the 3 conditions happen at the same time:

1. two or more points accessing the same data at the same time
2. at least one points writing to the data
3. no synchronization of the data access

It demonstrates how the rules of the borrow checker avoids this.  The authors
demonstrate that we can have one mutable reference or many immutable
references, but not multiple mutable references.  For example, the following
code is not acceptable:

```rust
let mut s = String::from("hello");

let r1 = &s; // no problem
let r2 = &s; // no problem
let r3 = &mut s; // BIG PROBLEM

println!("{r1}, {r2}, and {r3}");
```

In addition, it demonstrates how dangling references are avoided as well. ...
That didn't seem like a huge deal to me.  I get that one could do this in
C/C++, however, I am not sure when I have ever been temped to do such a thing.

Finally the section concludes with the "Rules of References":

> 1. At any given time, you can have either one mutable reference or any number
>    of immutable references.
> 2. References must always be valid.

### Blog topic sketch - scope in rust

One thing that it
doesn't touch on that, to me, seems interesting, is that the scope of a
variable ends on the last use of the variable, not at the end of the block.
(Maybe I missed it or perhaps it was not explained well... either way...)
We can see an example here:

The following code compiles and runs

```rust
fn main() {
    let mut s1 = String::from("hello");

    let r1 = &s1;
    let r2 = &s1;
    println!("{r1} and {r2}");

    let r3 = &mut s1;
    change(r3);
    println!("{r3}");
    println!("{s1}");
}

fn change(s: &mut String) {
    s.push_str(", world");
}
```

But this does not

```rust
fn main() {
    let mut s1 = String::from("hello");

    let r1 = &s1;
    let r2 = &s1;
    println!("{r1} and {r2}");

    let r3 = &mut s1;
    change(r3);
    println!("{r3} {s1}");
}

fn change(s: &mut String) {
    s.push_str(", world");
}
```

It is because r3 is till in scope in the println! line, but, when we break the
println into two lines, r3 is out of scope and so because there are no more
references in scope we can go back to using s1

### 4.3 Slices

This section introduced slices via strings.  We worked though the problem of
finding the first word in a string.  We started off by taking `&String` as
input and producing an uint that had the index of the first space `b' '`.  The
author explains why that is a terrible idea by demonstrating how one can clear
the string and then have a meaningless index.  Next, we we migrated our
solution to use a string slice and demonstrate how that same error would be
caught by the compiler with the new solution.

Overall, nothing too crazy here, slices are similar to slices in other
languages, with the addition of ownership rules.  I played around with the
examples but found I have a ways to go to get comfortable.

### 5.1 Defining and Instantiating Structs

Overall, nothing too interesting in this section.  It defines the syntax of
structs and a little about how the fields interact with ownership.  It seems
that most of the more interesting aspects use a feature called "lifetimes",
which will be covered in section 10. One item of note was that if on
moves some fields of a struct only those fields are invalid for future use.
That seems a little like a foot gun that one needs to keep aware of.

### 5.2 Structs examples

This sections goes though and example of using structs.  We start off my
representing a struct as two variables, width and height and then compute its
area.  We make the observation that this is a terrible design because there is
nothing that connects these two values. Next, we represent the rectangle as a
tuple which is better but still identify that it is easy to swap the width and
height.  Finally, we use a struct to represent the rectangle.  We pass the
rectangle into a function that uses the fields to compute the area.

### 5.3 Methods

In the previous section, we added a function that takes as input a rectangle
and returns the area.  This is neat, but it would be nice if we could organize
our code a little better so that it is easier to figure out what one does with
the rectangle.  In this section, we learn about how we can use `impl` blocks so
that we can add methods to stucts.  We run though a few examples for `area`,
`can_hold`.  In addition, I added a `max_side` for fun.

We learned that in the block we can use `Self` as an alias for the name of the
struct that we are implementing the methods for.  We also learned that for the
first argument, we can use `&self` in place of `self: &Self`.  After, I played
around a little more to do some examples in which we mutably borrow ownership
of self and double the width and double the width.   Pretty neat.

### 6.1 Enums

This section introduces enums.  Overall, I found it pretty straight forward.
Probably the most interesting thing is that we can create an enum where the
data for each value of the enum is different.  For example

```rust
struct Ipv4Addr { a: u8, b: u8, c: u8, d: u8 }
struct Ipv6Addr { addr: String }
enum IpAddr {
    V4(Ipv4Addr),
    V6(Ipv6Addr),
}
```

Which is kind of neat because.  I have no idea if it is a good idea, but it
would allow for "getting below" an abstraction if needed.  That is different in
that in go, the closes way that I can think of for simulating something like
this is with interfaces, a "tag" function and type casting, but that would be
pretty messy.

### 6.2 Match based control flow

This section introduces how do control flow using match.  It is pretty straight
forward in that you evaluate the arm for enum that matches the input. It is
nothing that I have not seen in other languages before but the examples were
fun to play with.

### 6.3 Concise Control Flow

This section introduces the if ... let syntax.  The idea is that it if we have some code like

```rust
let config_max = Some(3u8);
match config_max {
    Some(max) => println!("The maximum is configured to be {max}"),
    _ => (),
}
```

We can rewrite to avoid the "else do nothing" as follows:

```rust
let config_max = Some(3u8);
if let Some(max) = config_max {
     println!("The maximum is configured to be {max}")
}
```

We explored a few examples of when this is useful as well as a "early exit"
pattern (observe the else at the end).

```rust
fn early_exit_on_non_quarter(coin: Coin) -> Option<String> {
    let Coin::Quarter(state) = coin else {
        return None;
    };

    // ...
}
```

## Chapter 7

### 7.1 Packages and Crates

This section introduces crates.  It describes two types of crates the *binary
crate* and the *library crate*.  A binary crate which is a compiled program. It
has a `main.rs` as an entry point. A library crate is a library and has a
lib.rs as an entry point.  It defines a package, which is a collection of one
or more crates.  The Cargo.toml file defines how to build the crates.  The
package can contain many binary crates but only one library crate and must
contain at least one crate.  Cargo uses some implicit rules to know which files
to pass to rustc.  The chapter ends with an aside that mentions how to have
multiple binary crates in a package.  It didn't provide much information on how
to do that, but I went ahead and created it in `my-project`.

### 7.2 Control Scope and Privacy with Modules

This section walks though two projects that use modules.  The first uses a
garden example.  I implemented this and experimented with the code, but found
that the example and description didn't help much with leaning.  The second
used a restaurant analogy to create a library package.  Similarly, I
implemented the code and played with it a little, but didn't find it to be very
informative.  One thing that was interesting though was that the book gave the
module tree for the library create.  That was somewhat informative.  One item
to keep in mind was that all these crates were implicitly in a module named
"crate"., which is called the *crate root*.

### 7.3 Paths for Referring to an Item in the Module Tree

This section went though a lot of the mechanics of importing modules.  We can
import via an absolute path or a relative path.  For an absolute path, we start
with the crate name, which for a local crate is `crate` and for a dependency is
the name of the crate.  For a relative path we import from the current module
and use either super (that is the parent), self (that is the current module) or
an identifier.  I could not tell the difference between using `self` or
omitting self and just putting the identifier.  I suspect it is yet another
unneeded complexity of the language.

Next the section goes on to use and explain the pub keyword, provide some
examples of it and they lay out an annoyingly inconsistent set of rules for how
the keyword is used that do make it more ergonomic to use in practice, but are
annoying inconsistent. But for short, we use pub it exports only the item that
we described as public (not it's children).  That is, except for a enum, in
that case, it's children are automatically exported.

### 7.4 Bringing Paths into Scope with the `use` keyword

This section explains how to use the `use` keyword to bring paths into scope.
We learned a few quirks of conventions, saw how to make aliases with the `use X
as Y` syntax.  The section concludes with some sytatic sugar for bringing items
into scope.  For example, if we have many imports from the same module:

```rust
use std::cmp::Ordering;
use std::io;
use std::io::Write;
```

we could import it as:

```rust
use std::{cmp::Ordering, io, io::Write};
```

or

```rust
use std::cmp::Ordering;
use std::io::{self, Write};
```

We can also use globs like `use std::collections::*;` but it seems like similar
to python, that would make it hard to determine what is coming from where.


For a symbols with structure:
```rust
mod x {
    pub mod y {
        pub fn z(){}
        struct W{}
    }
}
```
When importing, the convention is that for the functions, we import the parent
of the function but the actual struct.  The exception is that if the struct
conflicts (for example `std::fmt::Result` and `std::io::Result`) we
differentiate with the parent.  Again... why not make it simple and just import
parents.  Yes we still have conflicts, but with nesting that would always be a
problem.

### 7.5 Separating Modules into Different Files

This section describes how to break up the modules into multiple files.  Using the symbol structure defined in the previous section, (assuming it is in `src/lib.rs`, we could restructure as:
```rust
// file src/x.rs
pub mod y;
```

```rust
// file src/x/y.rs
pub fn z() {}
struct W{}
```

