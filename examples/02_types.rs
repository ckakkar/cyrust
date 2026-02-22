fn main() {
    println!("=== Lesson 2: Data Types ===\n");

    // 1. Scalar Types
    // Integers: i8, u8, i16, u16, i32 (default), u32, i64, u64, i128, u128, isize, usize
    // C++ equivalent: char, short, int, long long, size_t
    let a: i32 = 10;
    let b: u32 = 20;
    println!("Signed: {}, Unsigned: {}", a, b);

    // Floating point: f32, f64 (default)
    // C++ equivalent: float, double
    let f = 2.5; // f64
    println!("Float: {}", f);

    // Boolean
    let t = true;
    println!("Bool: {}", t);

    // Character: char (4 bytes in Rust, represents a Unicode Scalar Value)
    // C++ equivalent: char (1 byte usually), char32_t
    let c = 'z';
    let emoji = '🦀';
    println!("Char: {}, Emoji: {}", c, emoji);

    // 2. Compound Types

    // Tuples: Fixed size, mixed types
    // C++ equivalent: std::tuple or struct (but lighter weight)
    let tup: (i32, f64, u8) = (500, 6.4, 1);
    let (x, y, z) = tup; // Destructuring
    println!("Tuple values: {}, {}, {}", x, y, z);
    println!("Tuple access: {}", tup.0); // Access by index

    // Arrays: Fixed size, same type. Allocated on STACK.
    // C++ equivalent: int arr[5] or std::array<int, 5>
    let arr: [i32; 5] = [1, 2, 3, 4, 5];
    println!("Array first element: {}", arr[0]);

    // Array with explicit type and size annotation
    let arr2: [i32; 3] = [10, 20, 30];
    
    // Initialize array with same value
    let arr3 = [3; 5]; // [3, 3, 3, 3, 3]
    println!("Array initialized with values: {:?}", arr3); // Debug print using {:?}
    
    // Index out of bounds checks happen at runtime (panic)
    // let index = 10;
    // let val = arr[index]; // PANIC! Rust prevents buffer overflows.
}
