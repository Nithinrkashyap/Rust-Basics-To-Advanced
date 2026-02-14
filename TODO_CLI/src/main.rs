use clap::{ Parser, Subcommand };
use std::io::{ Read, Write, self };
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
        id: usize,
    },
    Delete {
        id: usize,
    },
    Edit {
        id: usize,
        newtask: String,
    },
}

fn main() {
    let mut items: Vec<String> = Vec::new();
    let mut index = 0;

    loop {
        print!(">");
        io::stdout().flush().unwrap();

        //Take command as input
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let input_iter = input.split_whitespace();
        // let args = CLI::parse_from(std::iter::once("todo").chain(input_iter));
        // let args = CLI::parse_from(input_iter);
        // println!("args is {:?}", args);

        // match args.command {
        //     //task is String
        //     COMMANDS::Add { task } => {
        //         items.push(task.clone());
        //         println!("items array is {:?}", items);
        //         println!("task: {} is added at index:{} in todo", task, index);
        //         index = index + 1;
        //     }

        //     _ => {
        //         println!("The command not found.");
        //     }
        // };

        let parsed = CLI::try_parse_from(input_iter);

        match parsed {
            Ok(cli) => {
                match cli.command {
                    COMMANDS::Add { task } => {
                        items.push(task.clone());
                        println!("items array is {:?}", items);
                        println!("task: {} is added at index:{} in todo", task, index);
                        index = index + 1;
                    }

                    COMMANDS::List => {
                        for (index, value) in items.iter().enumerate() {
                            println!("index: {}, task: {}", index, value);
                        }
                    }

                    COMMANDS::Done { id } => {
                        if items.len() <= id {
                            println!("Out of index ");
                        } else {
                            println!("task of id :{} of task: {}, is completed", id, items[id]);
                        }
                    }
                    COMMANDS::Delete { id } => {
                        if items.len() <= id {
                            println!("Out of index ");
                        } else {
                            let removed_todo = items.remove(id);
                            println!("Task of: {} deleted at index: {}", removed_todo, id);
                            index = index - 1;
                        }
                    }

                    COMMANDS::Edit { id, newtask } => {
                        if items.len() <= id {
                            println!("Out of index ");
                        } else {
                            println!("Old task: {} at index: {}", items[id], id);
                            items[id] = newtask;
                            println!("Edited task: {} at index: {}", items[id], id);
                        }
                    }

                    _ => {
                        println!("command not found");
                    }
                }
            }

            Err(_) => {
                println!("❌ Command not found or invalid syntax. Try again.");
            }
        }
    }
}
