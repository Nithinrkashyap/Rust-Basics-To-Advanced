use std::io;

fn main() {
    println!("Hello, world!");
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read input");
    println!("Input is {}", input);

    //parse::<i32>() → Converts string to i32.
    // let number:i32= input.trim().parse().expect("Invalid number");
    // println!("number is {}",number)

    //eRROR hANDLING
    //input.trim().parse::<i32>() this returns Result<>(contains OK,ERR )
    match input.trim().parse::<i32>() {
        Ok(number) => println!("Number is {}", number),
        Err(_) => println!("Invalid number"),
    }

    println!("Input is {}", input)
}
