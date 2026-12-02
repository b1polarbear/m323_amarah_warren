// Competence 2C-Beginner
// Task: Higher-order functions, with an example:
// map / filter / fold from the iterator API.

// Pure Function - Transforms each element
pub fn map_example(numbers: &[i32]) -> Vec<i32> {
    numbers.iter().map(|x| x * 2).collect()
}

// Pure Function - Keeps only even numbers
pub fn filter_example(numbers: &[i32]) -> Vec<i32> {
    numbers.iter().copied().filter(|x| x % 2 == 0).collect()
}

// Pure Function - Combines elements into one result
pub fn fold_example(numbers: &[i32]) -> i32 {
    numbers.iter().fold(0, |acc, x| acc + x)
}

// Note: map, filter and fold are higher-order functions
// because they accept other functions as input.

pub fn run() {
    println!("\nCompetence 2C-Beginner");
    println!("----------------------");

    let numbers = vec![1, 2, 3, 4, 5];

    println!("Original numbers: {:?}", numbers);

    println!("\nMap - Transform elements");
    println!("---------------------------------------");

    println!("{:?}", map_example(&numbers));

    println!("\nFilter - Keep matching elements");
    println!("---------------------------------------");

    println!("{:?}", filter_example(&numbers));

    println!("\nFold - Combine elements");
    println!("---------------------------------------");

    println!("{}", fold_example(&numbers));
}

// Test Pure Functions
#[test]
fn test_map() {
    assert_eq!(map_example(&[1, 2, 3]), vec![2, 4, 6]);
}

#[test]
fn test_filter() {
    assert_eq!(filter_example(&[1, 2, 3, 4]), vec![2, 4]);
}

#[test]
fn test_fold() {
    assert_eq!(fold_example(&[1, 2, 3, 4, 5]), 15);
}
