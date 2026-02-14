// use crossbeam_channel::unbounded;
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    // let handle = thread::spawn(|| {
    //     // spawn a new thread
    //     for i in 1..5 {
    //         println!("Hi from the spawned thread: {}", i);
    //         thread::sleep(Duration::from_millis(1));
    //     }
    // });

    // for i in 1..5 {
    //     println!("Hi from the main thread: {}", i);
    //     thread::sleep(Duration::from_millis(1));
    // }

    // handle.join();

    // let data = vec![1, 2, 3];

    // let handle = thread::spawn(move || {
    //     println!("Data in new thread: {:?}", data);
    // });

    // handle.join().unwrap();

    // let data = vec![1, 2, 3];

    // let mut handles = vec![];
    // for _ in 1..5 {
    //     let data_cloned = data.clone();
    //     let handle = thread::spawn(move || {
    //         println!("Data in new thread: {:?}", data_cloned);
    //     });

    //     handles.push(handle);
    // }

    // drop(data);

    // for handle in handles {
    //     handle.join().unwrap();
    // }

    //Message passing

    // let (sender, receiver) = unbounded::<String>();

    // for i in 0..5 {
    //     let thread_sender = sender.clone();
    //     thread::spawn(move || {
    //         thread_sender
    //             .send(format!("Message from thread {}", i))
    //             .unwrap();
    //     });
    // }

    // for msg in receiver {
    //     println!("{}", msg);
    // }

    //Shared state

    // println!("Counter lock is : {:?}", counter.lock().unwrap());

    // //MutexGuard is a Smart Pointer to access the Inner value we have to derefernce
    // let mut num = counter.lock().unwrap();

    // println!("Num is : {:?}", num);
    // // num = num + 1;
    // *num += 1;

    // println!("Counter lock is : {:?}", counter.lock().unwrap());

    // println!("Counter is : {:?}", counter);

    //Shared state

    let counter = Arc::new(Mutex::new(0));
    println!("Initial reference count: {}", Arc::strong_count(&counter));

    let mut handles = vec![];

    for _ in 0..10 {
        let counter_clone = Arc::clone(&counter);
        println!("Reference count after clone: {}", Arc::strong_count(&counter));
        let handle = thread::spawn(move || {
            let mut num = counter_clone.lock().unwrap();
            *num += 1;
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Final counter is {}", *counter.lock().unwrap());
    println!("Final reference count: {}", Arc::strong_count(&counter));
}
