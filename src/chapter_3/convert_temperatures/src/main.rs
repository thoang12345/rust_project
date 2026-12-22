use std::io;

// use .to_lowercase() later

fn main() {
    println!("Converting temperatures!");

    loop {
        println!(
            "What units do you have? ('c' for celsius, 'f' for fahrenheit, or 'quit' to quit)"
        );
        let mut unit = String::new();

        io::stdin()
            .read_line(&mut unit)
            .expect("Failed to read line!");

        let unit: String = match unit.to_lowercase().trim().parse() {
            Ok(string) => string,
            Err(_) => continue,
        };

        match unit.as_str() {
            "quit" => {
                println!("Bye");
                break;
            }
            "c" => println!("Converting to fahrenheit!"),
            "f" => println!("Converting to celsius!"),
            _ => {
                println!("Invalid input!");
                continue;
            }
        }

        // assign a loop to a variable if you know it
        // might fail and you want to pass the result
        // to the rest of the code
        let temperature: f32 = loop {
            println!("Input the temperature:");
            let mut temperature = String::new();

            io::stdin()
                .read_line(&mut temperature)
                .expect("Failed to read line!");

            // checks if the user's input is a f32 number
            match temperature.trim().parse::<f32>() {
                Ok(num) => break num,
                Err(_) => {
                    println!("Please input a valid number!");
                    continue;
                }
            };
        };

        match unit.as_str() {
            "c" => {
                let fahrenheit: f32 = c_to_f(temperature);
                println!("Converted temperature: {fahrenheit}F");
            }
            "f" => {
                let celsius: f32 = f_to_c(temperature);
                println!("Converted temperature: {celsius}C");
            }
            _ => {
                println!("Invalid input!");
                continue;
            }
        }
    }
}

fn f_to_c(fahrenheit: f32) -> f32 {
    (fahrenheit - 32.0) * (5.0 / 9.0)
}

fn c_to_f(celsius: f32) -> f32 {
    (celsius * (9.0 / 5.0)) + 32.0
}
