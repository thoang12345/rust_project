fn main() {
    const LYRICS: [&str; 12] = [
        "Twelve drummers drumming",
        "Eleven pipers piping",
        "Ten lords a-leaping",
        "Nine ladies dancing",
        "Eight maids a-milking",
        "Seven swans a-swimming",
        "Six geese a-laying",
        "Five gold rings",
        "Four calling birds",
        "Three French hens",
        "Two turtle doves",
        "A partridge in a pear tree!",
    ];

    let mut n: usize = 1;

    while n < 13 {
        loop {
            match n {
                1 => break chorus("1st".to_string()),
                2 => break chorus("2nd".to_string()),
                3 => break chorus("3rd".to_string()),
                4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 => {
                    // the format!() here is just so we can place a number in the string
                    // rust makes this really annoying
                    let day: String = format!("{n}th");
                    break chorus(day);
                }
                _ => break,
            }
        }

        //println!("{}", n);

        let mut start: usize = 12 - n;
        //println!("Start: {}", start);
        let mut stop: usize = 0;
        //println!("Stop: {}", stop);
        while stop < n {
            if n == 1 {
                println!("{}", LYRICS[start]);
                break;
            }
            if start == 11 {
                println!("And {}", LYRICS[start].to_lowercase());
                break;
            }

            println!("{}", LYRICS[start]);

            start += 1;
            //println!("Start: {}", start);
            stop += 1;
            //println!("Stop: {}", stop);
        }

        n += 1;
        //println!("{}", n);
        println!("");
    }
}

fn chorus(day: String) {
    println!("On the {day} day of Christmas,\nmy true love sent to me:")
}
