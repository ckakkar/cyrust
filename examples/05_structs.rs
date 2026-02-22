fn main() {
    println!("=== Lesson 5: Structs & Enums ===\n");

    // 1. Structs
    // C++ equivalent: struct or class
    let rect = Rectangle { width: 30, height: 50 };
    println!("Rectangle: {:?}", rect); // Debug print
    println!("Area: {}", rect.area()); // Method call

    // Associated Function (Static method)
    let sq = Rectangle::square(10);
    println!("Square area: {}", sq.area());

    // 2. Enums
    // Rust enums are powerful (Algebraic Data Types). They can hold data.
    let m1 = Message::Quit;
    let m2 = Message::Write(String::from("hello"));
    let m3 = Message::Move { x: 10, y: 20 };

    process_message(m1);
    process_message(m2);
    process_message(m3);

    // 3. Option Enum (Null safety)
    // Rust has no `null`. It uses Option<T> { Some(T), None }
    let some_number = Some(5);
    let absent_number: Option<i32> = None;

    if let Some(n) = some_number {
        println!("Found number: {}", n);
    }
}

// Struct Definition
#[derive(Debug)] // Derive trait for printing
struct Rectangle {
    width: u32,
    height: u32,
}

// Implementation Block (Methods)
impl Rectangle {
    // Method (takes &self)
    fn area(&self) -> u32 {
        self.width * self.height
    }

    // Associated Function (doesn't take self, like static method)
    fn square(size: u32) -> Self {
        Self { width: size, height: size }
    }
}

// Enum Definition
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

fn process_message(msg: Message) {
    // MATCH Expression (Pattern Matching)
    // Must be exhaustive (handle all variants)
    match msg {
        Message::Quit => println!("Quit variant"),
        Message::Write(text) => println!("Text message: {}", text),
        Message::Move { x, y } => println!("Move to x: {}, y: {}", x, y),
        Message::ChangeColor(r, g, b) => println!("Color: {}, {}, {}", r, g, b),
    }
}
