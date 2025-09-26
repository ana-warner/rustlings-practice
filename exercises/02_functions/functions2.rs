// TODO: Add the missing type of the argument `num` after the colon `:`.
fn call_me(num:i32) {
    for i in 0..num { // range for 
        println!("Ring! Call number {}", i + 1);
    }
}
// function args must be type annotated

fn main() {
    call_me(3);
}
