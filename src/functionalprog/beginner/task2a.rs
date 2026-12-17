// Competence 2A Beginner
// Task: Ownership and borrowing, with examples.
// Show a move, an immutable borrow, a mutable borrow, and one compile error you deliberately provoked.

// MOVE: takes ownership of the finished shopping list
pub fn submit_list(list: String) {
    println!("Submitted shopping list: {list}");
}

// IMMUTABLE BORROW: read the shopping list
pub fn show_list(list: &String) {
    println!("Shopping list: {list}");
}

// MUTABLE BORROW: edit the shopping list
pub fn add_item(list: &mut String, item: &str) {
    list.push_str(", ");
    list.push_str(item);
}

pub fn run() {
    println!("-----------------------");
    println!("Competence 2A-Beginner");
    println!("-----------------------");

    let mut shopping_list = String::from("Milk");

    println!("\nImmutable borrow: read the list.");
    show_list(&shopping_list);

    println!("\nMutable borrow: add bread, then read the updated list.");
    add_item(&mut shopping_list, "bread");
    show_list(&shopping_list);

    println!("\nMove: hand over the finished list.");
    submit_list(shopping_list);

    // COMPILE ERROR: uncomment to trigger E0382 (borrow of moved value).
    // show_list(&shopping_list);
}

#[cfg(test)]
mod tests {
    use super::add_item;

    #[test]
    fn add_item_updates_the_shopping_list() {
        let mut shopping_list = String::from("Milk");

        add_item(&mut shopping_list, "bread");

        assert_eq!(shopping_list, "Milk, bread");
    }
}
