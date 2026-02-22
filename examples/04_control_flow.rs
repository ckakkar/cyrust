fn main() {
    println!("=== Lesson 4: Functions & Control Flow ===\n");

    // 1. `if` is an Expression
    // In C++, `if` is a statement. In Rust, it returns a value (like ternary operator ?:).
    let condition = true;
    let number = if condition { 5 } else { 6 }; // Blocks return the last expression
    println!("Number from if-expression: {}", number);

    // 2. Loops
    
    // a. `loop` (Infinite loop)
    // Can return a value with break!
    let mut counter = 0;
    let result = loop {
        counter += 1;
        if counter == 10 {
            break counter * 2; // Returns 20
        }
    };
    println!("Result from loop: {}", result);

    // b. `while` (Standard)
    while counter > 0 {
        // println!("Countdown: {}", counter);
        counter -= 1;
    }

    // c. `for` (Iterators)
    // C++ equivalent: for (const auto& item : collections)
    let a = [10, 20, 30, 40, 50];
    print!("For loop array: ");
    for element in a {
        print!("{} ", element);
    }
    println!();

    // Range-based for loop
    print!("Range loop: ");
    for number in 1..4 { // 1 to 3 (exclusive)
        print!("{} ", number);
    }
    println!();

    // 3. Functions
    let sum = add(5, 10);
    println!("Sum from function: {}", sum);
}

// Function with parameters and return type
// Implicit return: The last expression (without semicolon) is returned.
fn add(x: i32, y: i32) -> i32 {
    x + y // No semicolon! EQUIVALENT to: return x + y;
}
