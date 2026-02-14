use std::fs;

use my_proc_macro::{Hello, log_input, str_with_len};
use thiserror::Error;

#[derive(Hello)]
struct MyStruct;

#[derive(Error, Debug)]
pub enum MyError {
    #[error("File not found: {0}")]
    FileNotFound(String),

    #[error("Failed to parse the file: {0}")]
    ParseError(String),
}

fn read_file(path: &str) -> Result<String, MyError> {
    fs::read_to_string(path).map_err(|_| MyError::FileNotFound(path.to_string()))
}

fn main() -> Result<(), MyError> {
    let result = str_with_len!("Hello, World!");
    println!("{:?}", result);

    let result: i32 = add(3, 4);
    println!("result is :{}", result);

    let instance = MyStruct;
    instance.hello();

    match read_file("non_existent.txt") {
        Ok(content) => println!("File content: {}", content),
        Err(e) => {
            // println!("Couldn't find the file at: {}", path);
            eprintln!("Error: {}", e);
            // Handle file not found
        }
        Err(MyError::ParseError(reason)) => {
            println!("Failed to parse file: {}", reason);
            // Handle parse error
        }
    }

    let content = read_file("config.txt")?;
    println!("Config content: {}", content);

    Ok(())
}

#[log_input(INFO)]
fn add(a: i32, b: i32) -> i32 {
    a + b
}
