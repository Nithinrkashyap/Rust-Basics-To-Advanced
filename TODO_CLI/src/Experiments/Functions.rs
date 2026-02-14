fn greet(msg: String) -> () {
    println!("Message is {}", msg);
}

fn main() {
    let message = "hi";

    println!("message is {}", message);
    //"hi" is of type &str
    //"hi".to_string() -->String
    greet(message.to_string());
    //String::from() converts from &str to String
    greet(String::from("Hello"));

    let mut s = String::from("Hi");
    println!("address of s {}", &s);
    s.push_str(", Rust");
    println!("s is :{}", s);

    //    let mut x=10;
    //    let  y=&mut x;
    //    let mut lists:Vec<i32>=vec![1,2,3];
    //    println!("x address {:p}",y);
    //    println!("y address {}",&mut x);
    //    println!("lists :{:?}",lists);

    //    *y = *y+10;
    //    println!("y is {}",*y);

    let x = 10;
    //x is borrowed immutably
    let a = &x;

    //cannot borrow `x` as mutable because it is also borrowed as immutable
    //x is mutably borrowed
    // let b=&mut x;

    // Key Takeaways
    // ✔ Immutable references (&T) allow multiple simultaneous borrows.
    // ✔ Mutable references (&mut T) allow only one borrow at a time.
    // ✔ You cannot mix immutable and mutable references at the same time.
    // ✔ References must go out of scope before a new reference of a different type is created.

    //solution:
    let x1 = 10;

    {
        let a1 = &mut x1;
        let c = &x1;
        println!("a1 is :{}", a1);
    }

    let b1 = &x1;
    println!("b1 is {}", b1);
}
