fn main() {
    // TODO: Change the line below to fix the compiler error.
    // let x: i32; // fails because x is not initialized
    let x = 5;
    let x = 5; // allowed to redeclare x, gives warning. shows previos line as unused rather than reininitialzied

    // why does the compiler suggest swapping the order of the equality?
    if x == 10{
        println!("x is ten!");
    } else {
        println!("x is not ten!");
    }
}
