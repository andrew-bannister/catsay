use std::env::args;

fn main() {
    let message = args().nth(1)
        .expect("missing message");
    println!("{}", message);
    println!("  \\");
    println!("   \\");
    println!("     /\\_/\\");
    println!("     (o o)");
    println!("    =( I )=");
}
