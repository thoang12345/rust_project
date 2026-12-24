#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn can_hold(&self, rectangle: &Rectangle) -> bool {
        let rect1: u32 = self.width * self.height;
        let rect2: u32 = rectangle.width * rectangle.height;

        rect1 > rect2
    }
}

fn main() {
    // 1500
    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };
    // 400
    let rect2 = Rectangle {
        width: 10,
        height: 40,
    };
    // 2700
    let rect3 = Rectangle {
        width: 60,
        height: 45,
    };

    println!("Can rect1 hold rect2? {}", rect1.can_hold(&rect2));
    println!("Can rect1 hold rect3? {}", rect1.can_hold(&rect3));
}
