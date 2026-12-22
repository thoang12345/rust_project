fn main() {
    println!("Hello, world!");

    another_function();

    another_function_2(3);

    print_labeled_measurements(3133, 'g');

    let x = five();

    println!("I am going to print the value '5': {x}");
}

fn another_function() {
    println!("Another function.");
}

fn another_function_2(x: i32) {
    println!("The value of x is: {x}");
}

fn print_labeled_measurements(value: i32, unit_label: char) {
    println!("The measurement is: {value}{unit_label}");
}

fn five() -> i32 {
    5
}
