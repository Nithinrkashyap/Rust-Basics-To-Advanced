use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    // println!("args:{:?}", args);
    // args.next();
    // let length = args.clone().count();

    // for i in 0..length {
    //     println!("{}", args[i]);
    // }

    // match args.next() {
    //     Some(name) => println!("name is {}", name),
    //     None => println!("No other arguments are available"),
    // }

    println!("args is {:?}", args);

    let length = args.len();

    for i in 0..length {
        println!("args is {}", args[i]);
    }

    // let item: Option<String> = args.next();
    // println!("item is {:?}", item);

    let mut iter = args.clone().into_iter();
    println!("iterator is {:?}", iter);
    iter.next();
    for i in 1..length {
        println!("args is {}", args[i]);
    }
}
