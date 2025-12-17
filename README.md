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




