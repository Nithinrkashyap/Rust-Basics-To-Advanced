use std::{ fs::File, io::Write };

fn main() {
    let file = File::create("foo2.txt");
    // match file {
    //     Ok(mut f) => {
    //         println!("f is :{:?}", f);
    //         let data = b"hi there";
    //         match f.write_all(data) {
    //             Ok(f_write) => {
    //                 println!("f write :{:?}", f_write);
    //             }
    //             Err(_) => {}
    //         }
    //         println!("Created file successfully {:?}", f);
    //     }
    //     Err(err) => {
    //         println!("Error is: {:?}", err);
    //     }
    // }

}
