use std::io::{ Write, Read, self };
use clap::{ Parser, Subcommand };

#[derive(Parser, Debug)]
struct CLI {
    #[command(subcommand)]
    command: COMMANDS,
}

#[derive(Subcommand, Debug)]
enum COMMANDS {
    Add {
        task: String,
    },
    List,

    Done {
        id: i32,
    },
    Delete {
        id: i32,
    },
    Edit {
        id: i32,
        newtask: String,
    },
}
fn main() {
    let mut items: Vec<String> = Vec::new();
    let mut index = 0;
    loop {
        println!("helo");
        print!(">");
        io::stdout().flush().unwrap();
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        println!("Hello, {}!", input.trim());

        let args = input.split_whitespace();
        let cli = CLI::parse_from(std::iter::once("todo").chain(args));
        match cli.command {
            //task is String
            COMMANDS::Add { task } => {
                items.push(task.clone());
                println!("items array is {:?}", items);
                println!("task: {} is added at index:{} in todo", task, index);
                index = index + 1;
            }

            _ => {
                println!("The command not found.");
            }
        };
    }
}
