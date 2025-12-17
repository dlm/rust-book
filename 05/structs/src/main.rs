struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

struct Color(i32, i32, i32);
struct Point(i32, i32, i32);

fn build_user(email: String, username: String) -> User {
    return User {
        active: true,
        username,
        email,
        sign_in_count: 1,
    };
}

fn main() {
    let user1 = build_user(
        String::from("someusername123"),
        String::from("someone@example.com"),
    );

    let user2 = User {
        email: String::from("someother@example.com"),
        ..user1
    };

    println!("Hello, world!");
}
