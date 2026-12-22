use std::io;

fn main() {
    println!("Generate the nth Fibonacci number!");

    let nth: i32 = loop {
        println!("Define nth Fibonacci number (must be an integer): ");

        let mut nth: String = String::new();

        io::stdin()
            .read_line(&mut nth)
            .expect("Failed to read line!");

        match nth.trim().parse::<i32>() {
            Ok(num) => break num,
            Err(_) => {
                println!("Please input a valid, whole number!");
                continue;
            }
        }
    };

    let fib_num: i64 = fibonacci(nth);

    println!("{nth}th fibonacci number:");
    println!("{}", fib_num);
}

fn fibonacci(mut nth: i32) -> i64 {
    let mut a: i64 = 0;
    let mut b: i64 = 1;
    let mut next: i64;

    while nth > 0 {
        nth -= 1;
        next = a + b;

        // shift window
        a = b;
        b = next;
    }
    a
}
