use rand::Rng;
use rand::thread_rng;
use std::cmp;
use std::io;
fn main() {
    println!("Guess the number");
    println!("***************************************");

    let random_number = thread_rng().gen_range(1..=100);

    println!("The random number is {random_number}");

    loop {
        println!("Input your guess:");
        let mut guess = String::new();
        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u8 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("You guessed: {guess}");

        match guess.cmp(&random_number) {
            cmp::Ordering::Less => println!("Trop petit"),
            cmp::Ordering::Equal => {
                println!("Vous avez deviné");
                break;
            }
            cmp::Ordering::Greater => println!("Trop grand"),
        }
    }
}
