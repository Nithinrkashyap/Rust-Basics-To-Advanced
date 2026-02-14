use tokio::time::{Duration, sleep};




// async fn say_hello(){
//     println!("Hello");
//     sleep(Duration::from_secs(5)).await;
//     println!("World!")

// }

// #[tokio::main(flavor ="current_thread")]
#[tokio::main()]
async  fn main() {

    // let f=  say_hello();
    // f.await;
    // my_function().await;

    let mut  Handles =vec![];

    for i in 0..2{
       let handle=  tokio::spawn(async move{
            my_function(i).await;
        });
      Handles.push(handle);

    }

    for handle in Handles{
        handle.await.unwrap();
    }
}

async fn  my_function(i:i32){

    println!("{i}th I am async function");
    let s1 = read_from_db().await;
    println!("{i} 1st result is {s1}");
    let s2 = read_from_db().await;
    println!("{i} 1st result is {s2}")


}

async  fn read_from_db()-> String{

   
   sleep(Duration::from_secs(2)).await;

    "DB OUTPUT".to_owned()

}