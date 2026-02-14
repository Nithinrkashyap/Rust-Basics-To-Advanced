use std::fmt::Debug;

macro_rules! custom_debug {
    (
        $struct_name : ident
       {
           $(
            $field_name: ident   :  $type:ty
           )
           //sepearted by ,
           ,

          //    1 or more times
           +
           $(,)?
       }

    ) => {
        impl Debug for $struct_name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "Struct name is : {} \n", stringify!($struct_name))?;
                $(
                write!(f, "{} : {:?} \n ",stringify!($field_name), self.$field_name)?;
                )+

                return  write!(f,"");
            }
        }
    };
}

struct Person {
    name: String,
    age: u32,
}

struct Book {
    title: String,
    author: String,
}

custom_debug!(Person {
    name: String,
    age: u32,
});
custom_debug!(Book {
    title: String,
    author: String,
});

fn main() {
    let person = Person {
        name: "Nithin".to_owned(),
        age: 20,
    };

    let book = Book {
        title: "ABC".to_owned(),
        author: "Auth".to_owned(),
    };

    println!("Person is :{:?}", person);
    println!("Book is :{:?}", book);
}

// #[derive(Debug)]
// struct Person {
//     name: String,
//     age: u32,
// }

// // use std::fmt::{self};

// // impl fmt::Debug for Person {
// //     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
// //         write!(f, "Self is {:?} {}", self.name, self.age)
// //     }
// // }

// fn main() {
//     let person = Person {
//         name: "John".to_string(),
//         age: 30,
//     };

//     println!("Person is {:?}", person);
// }

// fn main() {
//     let some_unknown_value: Option<i32> = Some(5);

//     // match some_unknown_value {
//     //     Some(x) => println!("x is {}", x),
//     //     _ => println!("Err"),
//     // }

//     if let Some(x) = some_unknown_value {
//         println!("x is {}", x);
//     } else {
//         println!("No value");
//     }
// }
