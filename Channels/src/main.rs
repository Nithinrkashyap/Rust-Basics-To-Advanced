use std::sync::mpsc;
use std::thread;



fn main() {
 
    let (tx, rx)=  mpsc::channel::<String>();


//move keyword moves the tx sender into the new thread 
    thread::spawn( move|| {
        let message = String::from("Hi from thread ....");
        //when u send the message into the channel message is droped
        println!("tx send is {:?}",tx.send(message));
        println!("tx is {:?}",tx);
    });
  
    // println!("tx is {:?}",tx);
    //recv() block gets called when a message is received  and All senders are dropped (channel is closed)
    let received = rx.recv();
    match received{
        Ok(mesg)=>println!("received is {}", mesg),
        Err(err)=>println!("Err is :{err}")
    }
}
