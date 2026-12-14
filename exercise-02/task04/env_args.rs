// We need to include a library here
use std::env;

fn main() {
    // First version just uses the Rust default implementation for iterating the arguments.
    // All functionality here is hidden from use, we will discuss the details in a later exercise.
    for arg in todo!() { // TODO: Add the missing function call here.
        println!("{arg}");
    }

    // Second version does this by hand using a "loop".
    // Here, we have to do some manual work before we
    // can iterate - or better address - each argument by index
    //
    // 1) We need to "collect" the arguments into a data type we can iterate (e.g. a list)
    let my_args: Vec<String> = todo!().collect(); // TODO: Add the missing function call here.
    // 2) Define some counting variable (best: use type usize)
    let mut count: usize = 0;
    loop {
        // 3) Get each argument by current index (we start with 0)
        println!("{:?}", &my_args[count]);
        count += 1;
        // If our count reaches the size of our list, break the loop
        if count == my_args.len() {
            break;
        }
    }
}
