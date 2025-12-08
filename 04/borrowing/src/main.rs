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
