// Competence 2A Beginner
// Task: Ownership and borrowing, with examples.
// Show a move, an immutable borrow, a mutable borrow, and one compile error you deliberately provoked.

// Move - Transfers ownership
pub fn move_example() -> String {
    let book = String::from("Harry Potter");
    let friend = book;

    // COMPILE ERROR E0382: book no longer owns the value
    // println!("{}", book);

    friend
}

// Immutable borrow - Read without taking ownership
pub fn immutable_borrow(book: &String) -> usize {
    book.len()
}

// Mutable borrow - Change without taking ownership
pub fn mutable_borrow(book: &mut String) {
    book.push_str(" - Volume 2");
}

// Note: Multiple immutable borrows are allowed, but only one mutable borrow can be active at a time.
// Borrowing does not transfer ownership.

pub fn run() {
    println!("\nCompetence 2A-Beginner");
    println!("----------------------");

    println!("\nMove - Transfers ownership");
    println!("---------------------------------------");

    println!("Friend owns: {}", move_example());

    println!("\nImmutable Borrow - Read only");
    println!("---------------------------------------");

    let book = String::from("Harry Potter");

    println!("Length: {}", immutable_borrow(&book));
    println!("I still own: {}", book);

    println!("\nMutable Borrow - Read and change");
    println!("---------------------------------------");

    let mut book = String::from("Harry Potter");

    mutable_borrow(&mut book);

    println!("Updated book: {}", book);
}

// Test Move
#[test]
fn test_move() {
    assert_eq!(move_example(), "Harry Potter");
}

// Test Immutable Borrow
#[test]
fn test_immutable_borrow() {
    let book = String::from("Harry Potter");

    assert_eq!(immutable_borrow(&book), 12);
    assert_eq!(book, "Harry Potter");
}

// Test Mutable Borrow
#[test]
fn test_mutable_borrow() {
    let mut book = String::from("Harry Potter");

    mutable_borrow(&mut book);

    assert_eq!(book, "Harry Potter - Volume 2");
}
