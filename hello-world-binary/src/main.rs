mod kitchen_area;

// mod dining_area{
//         //parent module

//     }

mod dining_area;

fn main() {
    self::dining_area::order_apple();
    // self::kitchen_area::make_dish("apple".to_string());
}

// mod user{

//     pub(crate) struct User{
//         pub(crate) name: String,
//         pub(crate) age: u32,
//      }

//     pub(crate) fn new(name: String, age:u32)->User{
//         User{name, age}
//      }
// }

// // mod admin{
// //      use crate::user::User;

// // }

// fn main(){

//     let user = user::new("n".to_string(),30);
//     println!("Name is {} age is {}", user.name, user.age);
// }
