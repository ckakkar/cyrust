fn main() {
    println!("=== Lesson 1: Variables, Mutability, and Shadowing ===\n");

    // 1. Immutability by default
    // C++ equivalent: const int x = 5;
    let x = 5;
    println!("Immutable x: {}", x);
    // x = 6; // UNCOMMENT TO SEE ERROR: cannot assign twice to immutable variable

    // 2. Mutability
    // C++ equivalent: int y = 10;
    let mut y = 10;
    println!("Mutable y before: {}", y);
    y = 20;
    println!("Mutable y after: {}", y);

    // 3. Shadowing
    // This is unique to Rust (mostly). You can redeclare a variable with the same name.
    // It can even change the type!
    let spaces = "   "; // type: &str
    println!("spaces (string): '{}'", spaces);
    
    let spaces = spaces.len(); // type: usize. This shadows the previous 'spaces'.
    println!("spaces (length): {}", spaces);

    // Note: This is different from mutability. Somehow but I do not know how it works. 
    // let mut spaces = "   ";
    // spaces = spaces.len(); // ERROR: expected &str, found usize

    // 4. Constants
    // C++ equivalent: const int MAX_POINTS = 1000; (or constexpr)
    // Must strictly be annotated. Computed at compile time.
    const MAX_POINTS: u32 = 100_000;
    println!("Constant MAX_POINTS: {}", MAX_POINTS);
}
