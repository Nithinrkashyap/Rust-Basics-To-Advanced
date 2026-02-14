// fn takes_ownership(s:String){
//     println!("recevied string is:",s);

// }

//return ownership
fn takes_ownership(s: String) -> String {
    println!("recevied string is: {}", s);
    s //returning ownership
}

fn does_take_ownership(s: &String) {
    println!("recevied string is: {}", s);
}
fn main() {
    let msg: String = String::from("hello");
    //ownership of the variable msg is moved to func
    let msg = takes_ownership(msg);
    println!("{}", msg); //no longer be valid

    let text: String = String::from("line");
    does_take_ownership(&text);
    println!("text :{}", text)
}
