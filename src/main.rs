use std::io;
use text_io::read;
use rand::Rng;
const PI: f64 = 3.148;

fn main()
{
    //print!("Heloo World\n"); //this is a comment
    /*This is a big 
    
    
    comment */

    /* 
    let name: &str= "Cyrus";
    let mut age: i32= 26;
    println!("Age before is {}", age);
    age = 98;
    println!("Name is {} amd age is {}", name, age);

    let score: f64= 86.567;
    println!("Score is {}", score);

    let flag: bool= true;

    println!("this is very {}", flag);

    let chore: char= 'F';
    println!("this is a {}", chore);
    println!("PI is {}", PI);
    */


    /*
    print!("Enter the first number: ");
    let x: i32 = read!();

    print!("Enter the second number: ");
    let y: i32 = read!();

    println!("x is {x} and y is {y}");

    let sum: i32 = x + y;
    println!("sum is {sum}");

    let difference: i32 = x - y;
    println!("difference is {difference}");

    print!("What is you name: ");
    let name: String = read!();

    println!("Hi, {}", name);
    */
    println!("GUESS THE NUMBER GAME");

    print!("Please input your guess: ");
    let guess: String = read!();
    println!("You guessed: {}", guess);
    let guessNum = rand::rng().random_range(1..=10);
    println!("The random number is: {}", guessNum);
} 
