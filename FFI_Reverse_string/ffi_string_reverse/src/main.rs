use std::ffi::{CStr, CString, c_char};

unsafe extern "C" {

    unsafe fn reverse_string(s: *mut c_char, len: i32) -> *mut c_char;
}

fn main() {
    //There is some string
    let s = String::from("Hi I am Rust...");
    let len = s.len() as i32;
    let C_string = CString::new(s).unwrap().into_raw();

    let result = unsafe { reverse_string(C_string, len) };
    println!("Result is {:?}", result);

    //Convert raw pointer to a Rust String

    //cstr
    let result_cstr = unsafe { CStr::from_ptr(result) };
    let result_string = result_cstr.to_string_lossy().into_owned();

    println!("Reversed string: {}", result_string);
}
