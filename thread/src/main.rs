use std::{thread, time::Duration};

fn main() {
    //How to write an anynonymus function
    // let fun =||{
    //     println!("Hello");
    // };

    // fun();

    // let x = vec![1,2,3];

    // let print_x = move||{
    //     println!("x is :{:?}",x);
    // };

    // print_x();
    // println!("x is :{:?}",x);

    let handle = thread::spawn(|| {
        for i in 1..=4 {
            println!("Thread: counting {}", i);
            thread::sleep(Duration::from_millis(500));

            // if i==3{
            //     panic!("problem in thread....")
            // }
        }
    });

    println!("handle is :{:?}", handle);

    for i in 1..=3 {
        println!("Main: counting {}", i);
        thread::sleep(Duration::from_millis(300));
    }

    //join() blocks the current thread (usually the main thread)
    match handle.join() {
        Ok(_) => println!("Thread completed successfully"),
        Err(_e) => {
            println!("Thread panicked!{:?}", _e);
        }
    }
}
