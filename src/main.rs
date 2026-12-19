use std::env::args;

fn main() {
    let message = args().nth(1)
        .expect("missing message");
    println!("{}", message);
}
