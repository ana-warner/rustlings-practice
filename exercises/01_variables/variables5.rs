fn main() {
    let number = "T-H-R-E-E"; // Don't change this line
    println!("Spell a number: {number}");

    // TODO: Fix the compiler error by changing the line below without renaming the variable.
    let number = 3;
    // can change the type of the number after it is devlared, but need to use let
    // this is calle dshadowing when you reuse a var name with let (the later overhsadows the former)
    // using let (and shadowing) means we can perfom a few transformations on a var but it will still be immutable after
    // use let to change a variable type but keep the same name. a mut var can't have its type changed
    // bad:
    // let mut spaces = "     ";
    // spaces = spaces.len(); //error: cant change type of mut var without shadowing
    println!("Number plus two is: {}", number + 2)
}
