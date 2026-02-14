fn main() -> Result<(), Box<dyn std::error::Error>> {
    let x = "some_string".to_string();

    let random_function = || {
        &x // This closure captures `x` from its environment
    };

    println!("{:?}", random_function());
    println!("X is {:?}", x);
    println!("{:?}", random_function());
    Ok(())
}
