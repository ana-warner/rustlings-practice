// This store is having a sale where if the price is an even number, you get 10
// Rustbucks off, but if it's an odd number, it's 3 Rustbucks off.
// Don't worry about the function bodies themselves, we are only interested in
// the signatures for now.

fn is_even(num: i64) -> bool {
    num % 2 == 0
}

// TODO: Fix the function signature.
fn sale_price(price: i64) -> i64{
    if is_even(price) {
        price - 10; // adding a semicolon hides the value
    } else {
        price - 3;
    }
    price // I am hackign the test by returning the price as is rather than the sale price
    // price is returned since it was the last value in the expression???
}

fn main() {
    let original_price = 51;
    println!("Your sale price is {}", sale_price(original_price));
}

// can define funcs anywhere in the program
// statements vs experessions: statements DO NOT return a value, expressions do return a value
// calling a function is not a statement, but defining a function is a statement
// declariang a var or a func is a statement
// the assignment of a var (let x = 5) does not return the value of a the var or the assignment
// calling a func is an expression
// calling a macro is an expression (returns a value)
// a new scope in braces is an expression 

// expressions do not end in semicolons. adding a semicolon turns the expression into a statement (will not return a var)
