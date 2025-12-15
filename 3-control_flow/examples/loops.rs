fn main() {
    // loop
    let mut count = 0;
    loop {
        if count == 3 {
            break;
        }
        println!("count = {}", count);
        count += 1;
    }

    // while
    let mut n = 3;
    while n != 0 {
        println!("{}!", n);
        n -= 1;
    }

    // for
    for i in 1..4 {
        println!("i = {}", i);
    }
}
