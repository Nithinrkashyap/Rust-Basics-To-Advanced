
#[derive(Debug)]
struct User{
    username: String,
    email: String,
    sign_in_count: u64,
    active: bool,
}

struct Color(i32, i32, i32);
struct Point(f32, f32, f32);


fn main() {

    println!("Hello, world!");
    let user1 =User{
        email: String::from("alice@example.com"),
        username: String::from("alice123"),
        active: true,
        sign_in_count: 1,
    };
    println!("User: {}, Email: {}", user1.username, user1.email);
    let user2 = User {
        email: String::from("bob@example.com"),
        username: String::from("bob456"),
        ..user1
    };

    println!("User2: {:?}",user2 );

    //Destructuring of tuples:
    let person =("Alice", 30, "ds");
    let (name, age, role) =person;
    println!("Name is {name} age is {age} Role is {role}");
    println!("person is {:?}", person);


    let mut tuple = (String::from("Tuple"),42);
    let (ref text, mut number) = tuple;
    
    number=number+1;
    tuple.1=number;
    println!("Text: {}, Number: {}", text, number);
    println!("Tuple still accessible: {:?}", tuple);
    

    let black =Color(255, 6,9);
let point:Point = Point(2.1, 3.7,6.9);

println!("R is :{} G is: {} B is :{}", black.0, black.1, black.2);

let Color(r, g, b)  =black;

println!("r is {r} g is {g} b is {b}");

}
