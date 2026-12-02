// Competence 2B-Beginner
// Task: First-class functions, with an example.
// Store one in a variable, pass it, return it,
// and put several in a collection.

// Pure Function - Doubles a number
pub fn double(x: i32) -> i32 {
    x * 2
}

// Pure Function - Triples a number
pub fn triple(x: i32) -> i32 {
    x * 3
}

// Pass a function as a parameter
pub fn apply_function(function: fn(i32) -> i32, x: i32) -> i32 {
    function(x)
}

// Return a function
pub fn get_function() -> fn(i32) -> i32 {
    double
}

pub fn run() {
    println!("\nCompetence 2B-Beginner");
    println!("----------------------");

    println!("\nStore a function in a variable");
    println!("---------------------------------------");

    let operation: fn(i32) -> i32 = double;
    println!("{}", operation(5));

    println!("\nPass a function");
    println!("---------------------------------------");

    println!("{}", apply_function(triple, 5));

    println!("\nReturn a function");
    println!("---------------------------------------");

    let returned_function = get_function();
    println!("{}", returned_function(5));

    println!("\nCollection of functions");
    println!("---------------------------------------");

    let functions: Vec<fn(i32) -> i32> = vec![double, triple];

    for function in functions {
        println!("{}", function(5));
    }
}

// Test Pure Functions
#[test]
fn test_double() {
    assert_eq!(double(5), 10);
    assert_eq!(double(0), 0);
}

#[test]
fn test_triple() {
    assert_eq!(triple(5), 15);
    assert_eq!(triple(0), 0);
}

// Test passing a function
#[test]
fn test_apply_function() {
    assert_eq!(apply_function(double, 5), 10);
    assert_eq!(apply_function(triple, 5), 15);
}

// Test returning a function
#[test]
fn test_get_function() {
    let function = get_function();

    assert_eq!(function(5), 10);
}

// Test collection of functions
#[test]
fn test_function_collection() {
    let functions: Vec<fn(i32) -> i32> = vec![double, triple];

    assert_eq!(functions[0](5), 10);
    assert_eq!(functions[1](5), 15);
}
