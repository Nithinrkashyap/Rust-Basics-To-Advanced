
use warp::Filter;

#[tokio::main(flavor="current_thread")]
async  fn main() {
   

    // let hello=  warp::path::end().map(||{
    //     return "Hello world";
    // });

    let index = warp::get().and(warp::path::end())
    .and(warp::fs::file("templates/index.html"));
    
    println!("Server running at http://localhost:8080");
    warp::serve(index)
    .run(([127,0,0,1],8080)).await;


}
