#[derive(Debug)]
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}

#[derive(Debug)]
enum UsState {
    Alabama,
    Alaska,
    // --snip--
}

impl UsState {
    fn name_in_english(&self) -> &str {
        match self {
            UsState::Alabama => "Alabama",
            UsState::Alaska => "Alaska",
            // --snip--
        }
    }

    fn existed_in(&self, year: u16) -> bool {
        match self {
            UsState::Alabama => year >= 1819,
            UsState::Alaska => year >= 1959,
            // -- snip --
        }
    }
}

fn value_in_cents(coin: &Coin) -> u8 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(_) => 25,
    }
}

fn names_in_english(coin: &Coin) -> String {
    match coin {
        Coin::Penny => "penny".to_string(),
        Coin::Nickel => "nickel".to_string(),
        Coin::Dime => "dime".to_string(),
        Coin::Quarter(state) => format!("quarter from {}", state.name_in_english()),
    }
}
fn verbose_example() {
    let config_max = Some(3u8);
    match config_max {
        Some(max) => println!("The maximum is configured to be {max}"),
        _ => (),
    }
}

fn concise_example() {
    let config_max = Some(3u8);
    if let Some(max) = config_max {
        println!("The maximum is configured to be {max}")
    }
}

fn verbose_coin() {
    let coin = Coin::Quarter(UsState::Alabama);
    // let coin = Coin::Penny;
    let mut count = 0;
    if let Coin::Quarter(state) = coin {
        println!("State quarter from {state:?}!")
    } else {
        count += 1
    }

    println!("count is {count}")
}

fn happy_path(coin: Coin) -> Option<String> {
    let Coin::Quarter(state) = coin else {
        return None;
    };

    if state.existed_in(1900) {
        Some(format!("{state:?} is pretty old, for America!"))
    } else {
        Some(format!("{state:?} is relatively new."))
    }
}

fn main() {
    verbose_example();
    concise_example();

    verbose_coin();

    if let Some(it) = happy_path(Coin::Quarter(UsState::Alaska)) {
        println!("{}", it);
    }
}
