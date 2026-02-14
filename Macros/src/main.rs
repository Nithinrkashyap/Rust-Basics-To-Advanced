// macro_rules! is_type {
//     ($type: ty) => {
//         println!("Type is {}", stringify!($type));
//     };
// }

// macro_rules! my_vec {

//     (

//        $($x: expr)

//        //seperater for arguments    ,
//        ,

//        //0 or more times
//        *

//     ) => {
//         {

//             let mut temp = Vec::new();
//             $(
//                 temp.push($x);
//             )*
//            temp

//         }

//     };
// }

// macro_rules! create_fn {
//     ($fn_name:ident) => {
//         fn $fn_name() {
//             println!("You called {}", stringify!($fn_name));
//         }
//     };
// }

// macro_rules! examples {
//     ($var_name :ident) => {
//         println!("{}", stringify!($var_name));
//     };
// }

// #[macro_export]
// macro_rules! my_macro {
//     () => {
//         $crate::Outer_mod::Inner_mod::some_function();
//     };
// }

// pub mod Outer_mod {

//     pub mod Inner_mod {
//         pub fn some_function() {
//             println!("Hello from current crate");
//         }
//     }
// }

// // create_fn!(my_function);
// fn main() {
//     // is_type!(bool);
//     // let v = my_vec![1, 2, 3];
//     // println!("{:?}", v);

//     // my_function();
//     // examples!(my_var);
//     my_macro!();
// }
// pub fn some_function() {
//     println!("Hello, World!");
// }

// mod a {
//     use super::some_function;
//     pub(crate) fn test() {
//         some_function();
//     }
// }

// fn main() {
//     a::test();
// }

// macro_rules! numbertoword {
//     ($num: expr) => {
//         match $num {
//             1 => "One",
//             2 => "Two",
//             3 => "Three",
//             4 => "Four",
//             _ => "Other number",
//         }
//     };
// }

// macro_rules! match_all {
//     ($($other:tt)*) => {
//         println!("Matched: {:?}", stringify!($($other)*));
//     };
// }

macro_rules! recognize_tree {
    (larch) => {
        println!("Recognized the Larch tree!");
    };
    (oak) => {
        println!("Recognized the Oak tree!");
    };
    ($($other:tt)*) => {
        println!("Unknown tree!")
    };
}

macro_rules! call_with_larch {
    ($call_back: ident) => {
        $call_back!(larch);
    };
}

macro_rules! Count_tokens {
    () => {
        0
    };

    ($_first_tt:tt   $($rest_tt:tt)*  ) => {

         1+ Count_tokens!( $($rest_tt)*)
    };
}

fn main() {
    // let value = 42;

    // match value {
    //     1 => println!("One"),
    //     2 => println!("Two"),
    //     3 => println!("Three"),
    //     4 => println!("Four"),
    //     _ => println!("Other number"), // Default case
    // }
    // println!("Number to word is {}", numbertoword!(value));
    // match_all!(if let Some(x) = Some(4) {});
    recognize_tree!(larch);
    // recognize_tree!();
    call_with_larch!(recognize_tree);

    let res: i32 = Count_tokens!(a b c d e);
    println!("Res is {:?}", res);
}
