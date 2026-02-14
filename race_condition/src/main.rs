use std::sync::mpsc;
use std::thread;
// use std::time::Duration;


fn race_condition_attempt(){
    let mut counter =0;
   
    let (tx, rx) = mpsc::channel::<i32>();
    

    for _ in 0..5{
       let tx = tx.clone();

        thread::spawn( move||{
            counter=counter+1;
            tx.send(counter);
            
        });
    }


    drop(tx);

    for _ in 0..5{
        let received= rx.recv();
        match received{
            Ok(_) => println!("Final counter is {:?}", received.unwrap()),
            Err(e) => println!("Err is {}",e),
         }
    }

}


// fn safe_counter(){
//     let (tx, rx) = mpsc::channel::<i32>();

//     for i in 0..5{
//         let tx =tx.clone();
//         thread::spawn(move || {
//             tx.send(i).unwrap();
//         });
//     }

//     drop(tx);


//      for receiver in rx{
//         println!("Receiver is {receiver}");
//      }

// }

fn main() {
    // println!("=== Safe Counter Example ===");
    // safe_counter();

    race_condition_attempt()
}
