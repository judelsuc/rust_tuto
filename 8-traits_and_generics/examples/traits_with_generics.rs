trait Greet {
    fn greet(&self);
}

struct Robot;

impl Greet for Robot {
    fn greet(&self) {
        println!("Beep boop!");
    }
}

fn print_greeting<T: Greet>(item: &T) {
    item.greet();
}

fn main() {
    let r = Robot;
    print_greeting(&r);
}
