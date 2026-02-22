fn main() {
    println!("=== Lesson 3: Ownership & Borrowing ===\n");

    // 1. Ownership & Move Semantics
    // In C++, assigning objects usually copies them (copy constructor).
    // In Rust, for non-primitive types (like String), assignment MOVES ownership.
    
    let s1 = String::from("hello");
    let s2 = s1; // s1 is MOVED to s2. s1 is now INVALID.
    
    // println!("s1: {}", s1); // ERROR: value borrowed here after move
    println!("s2: {}", s2); // s2 owns the data

    // To copy deep data, valid cloning is explicit:
    let s3 = s2.clone();
    println!("s2: {}, s3: {}", s2, s3); 

    // Primitives (integers, bools, etc.) implement the `Copy` trait, so they copy implicitly.
    let x = 5;
    let y = x; // Copy, not move.
    println!("x: {}, y: {}", x, y);


    // 2. Borrowing (References)
    // C++ equivalent: const T& (Immutable Reference)
    
    let s4 = String::from("Rust");
    print_length(&s4); // Pass a reference. s4 is NOT moved.
    println!("s4 is still valid: {}", s4);

    // 3. Mutable References
    // C++ equivalent: T& (Mutable Reference)
    // Rule: You can have EITHER one mutable reference OR many immutable references. Never both.
    
    let mut s5 = String::from("Hello");
    change_string(&mut s5);
    println!("Modified s5: {}", s5);

    // Demonstration of the rule:
    let r1 = &s5;
    let r2 = &s5;
    println!("Immutable borrows: {}, {}", r1, r2);
    
    // let r3 = &mut s5; // ERROR: cannot borrow `s5` as mutable because it is also borrowed as immutable
    // println!("Mutable borrow: {}", r3);
    
    // Scopes matter! r1 and r2 are no longer used here, so a mutable borrow would be okay now.
    let r3 = &mut s5;
    r3.push_str(" World");
    println!("Ref changed it again: {}", r3);
}

fn print_length(s: &String) {
    println!("Length of '{}' is {}", s, s.len());
} // s goes out of scope, but since it's a reference, nothing happens to the original data.

fn change_string(s: &mut String) {
    s.push_str(", world!");
}
