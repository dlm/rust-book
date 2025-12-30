#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    fn square(size: u32) -> Self {
        Self {
            width: size,
            height: size,
        }
    }

    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn max_side(&self) -> u32 {
        if self.width > self.height {
            self.width
        } else {
            self.height
        }
    }

    fn can_hold(&self, other: &Self) -> bool {
        self.width > other.width && self.height > other.height
    }

    fn double_width(&mut self) {
        self.width = self.width * 2;
    }
}

fn main() {
    let mut rect1 = Rectangle::new(30, 50);

    println!(
        "The area of the rectangle is {} square pixels.",
        rect1.area()
    );

    println!(
        "The length of the rectangle's max side is {}.",
        rect1.max_side()
    );

    let square = Rectangle::square(50);

    println!(
        "Can the first rectangle hold the square? {}",
        rect1.can_hold(&square)
    );

    let rect3 = Rectangle {
        width: 29,
        height: 35,
    };

    println!(
        "Can the first rectangle hold the second rectangle? {}",
        rect1.can_hold(&rect3)
    );

    println!("The width is {}", rect1.width);
    rect1.double_width();
    println!("After double it is is {}", rect1.width);
}
