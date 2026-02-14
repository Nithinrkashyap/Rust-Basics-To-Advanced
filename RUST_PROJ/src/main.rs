use std::io;

fn main() {

    // let x=5;
    // //Basically "s" means readonly and it is of type &str and immutable
    // let c:&str="s";
    // let tupple:(i32,char, f32)=(1,'a',2.99);
    // println!("1st value in tupple is: {}",tupple.2);

    // println!("c={}",c);
    // println!("x={}",x);
    // let mut s1:String = String::from("Hello");
    
    // println!("s1 is : {}",s1);
    // s1.push_str("world");
    // println!("Hello, world!");

    // let string: &str = "RUST";
    // let a=String::from(string);
    // greet("Good morning");


    // let mut count=0;

// loop{
//      println!("Count is{count}");
//      count=count+1;
// }

//"who are you" is stored in heap
//     let b = String::from("who are you");
//     let d=b;
//     // println!("is b exists :{b}");

// let z1=5;
// let z2=z1;
// println!("z1 is: {z1}");


// let zyx = String::from("hello");

// let len = calculate_length(&zyx); // borrow s
// println!("The length of '{}' is {}", zyx, len);


   let word = String::from("rust");
   let Firstch = first_char(word);
   println!("First char = {}", Firstch);
//    println!("Word still valid: {}", word);
   
   let mut x=8;
   let ans:i32= sum(x);
   println!("ans is :{}", ans);
   println!("x is : {}", x);

}

fn sum(mut x:i32)->i32 {
    
    x =x+1;
    return x;
}


fn first_char(s: String) -> String {
    //this is of type &str
     s[0..1].to_string()
    }

// fn calculate_length(s: &String) -> usize {
//     return s.len();  // s is borrowed, not owned
// }
// fn greet(name: &str) {
//     println!("HELLO {name}")
// }