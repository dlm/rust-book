fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[..i];
        }
    }
    return &s[..];
}

fn main() {
    let s = "He llo, world!";
    let w = first_word(&s);
    println!("{w}");
}
