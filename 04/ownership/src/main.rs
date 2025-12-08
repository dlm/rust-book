fn main() {
    let s1 = gives_ownership();
    let s2 = String::from("hello");
    let s3 = takes_and_gives_back(s2);

    let s4 = String::from("hello");
    takes_ownership(s4);

    let x = 5;
    makes_copy(x);

    println!("x = {x}, s1 = {s1}, s3 = {s3}");
}

fn takes_ownership(some_string: String) {
    println!("{some_string}");
}

fn takes_and_gives_back(some_string: String) -> String {
    println!("{some_string}");
    return some_string;
}

fn gives_ownership() -> String {
    return String::from("yours");
}

fn makes_copy(some_integer: i32) {
    println!("{some_integer}");
}
