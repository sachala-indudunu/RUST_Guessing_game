//bringing the io library into scope from the standard library known as std
use std::io; 
use std::cmp::Ordering;
use rand::Rng; //bringing the Rng trait into scope from the rand crate

fn main() {
    println!("Guess the number!");

    let secret_number= rand::thread_rng().gen_range(1..=10);

    loop {
        println!("Please input your guess.");
    
        //Creating a mutable variable named guess to store the user's input
        let mut guess = String::new(); //This will create a new empty string
    
        io::stdin()
            .read_line(&mut guess) //This function will take the user input and place it into the guess variable
            .expect("Failed to read line"); //This will handle any errors that may occur during input
    
        //shadowing the previous guess variable with a new one that will store the parsed integer value
        let guess: i32 = match guess.trim().parse(){
            Ok(num) => num,
            Err(_) => {
                println!("Please enter a valid number!");
                continue;
            }
        }; //This will convert the string input into an integer
    
        println!("You guessed: {guess}");
    
            match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal =>{
                println!("You win!");
                break;
            }
        }
    }
    println!("The secret number is: {secret_number}");

}