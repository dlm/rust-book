enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}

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

fn coin_example() {
    let penny = Coin::Penny;
    let nickel = Coin::Nickel;
    let dime = Coin::Dime;
    let quarter = Coin::Quarter(UsState::Alabama);
    let quarter2 = Coin::Quarter(UsState::Alaska);

    for coin in [penny, nickel, dime, quarter, quarter2] {
        println!(
            "There are {} cents in a {}",
            value_in_cents(&coin),
            names_in_english(&coin)
        );
    }
}

fn plus_one(x: Option<i32>) -> Option<i32> {
    match x {
        None => None,
        Some(i) => Some(i + 1),
    }
}

fn plus_one_v2(x: Option<i32>) -> i32 {
    match x {
        None => 0,
        Some(i) => i + 1,
    }
}

fn match_example() {
    let five = Some(5);
    let six = plus_one(five);
    let none = plus_one(None);
    println!("plus_one(Some(5)) = {:?}", six);
    println!("plus_one(None) = {:?}", none);

    let start: Option<i32> = None;
    let zero = plus_one_v2(start);
    let one = plus_one_v2(Some(0));
    println!("plus_one_v2(None) = {}", zero);
    println!("plus_one_v2(Some(0)) = {}", one);
}

fn add_fancy_hat() {
    println!("Adding a fancy hat");
}

fn remove_fancy_hat() {
    println!("Removing a fancy hat");
}

fn move_player(num_spaces: i32) {
    println!("Moving player {} spaces", num_spaces);
}

fn reroll() {
    println!("reroll");
}

fn catch_all_example() {
    let dice_roll = 4;
    println!("With v1 rules:");
    match dice_roll {
        3 => add_fancy_hat(),
        7 => remove_fancy_hat(),
        other => move_player(other),
    }

    println!("With v2 rules:");
    match dice_roll {
        3 => add_fancy_hat(),
        7 => remove_fancy_hat(),
        _ => reroll(),
    }

    println!("With v3 rules:");
    match dice_roll {
        3 => add_fancy_hat(),
        7 => remove_fancy_hat(),
        _ => (),
    }
    println!("...if nothing was above, we hit the nothing happens arm");
}

fn main() {
    println!("======= Coin Example ======");
    coin_example();
    println!("");
    println!("======= Match Example ======");
    match_example();
    println!("");
    println!("======= Catch All  Example ======");
    catch_all_example();
}
