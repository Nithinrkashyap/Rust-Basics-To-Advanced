

enum Directions{
    left,
    right,
    up,
    down,
}

fn main() {
    //gets allocated in stack
    let mut arr = [10, 20, 30, 40, 50];
    //slice is a &[i32] (an immutable slice).
    let  mut slice = &mut arr[0..2];
    slice[0]=1;
    println!("Slice = {:?}", slice);
    println!("Array still usable = {:?}", arr);
    
    let owned_copy = &arr[0..4].to_vec();
    println!("Owned copy is: {:?}", owned_copy);
    println!("Array still usable = {:?}", arr);
    

    let num=7;

    match num {
        1 =>println!("1"),
        7 =>println!("7"),
        _ => println!("none")
    }

    let numbers= vec![1,2,3,5];

    let ans = find_even(numbers);
    println!("ans is :{}", ans);
    // for num in &numbers{
    //     println!("Number: {}", num);
    // }
    // println!("numbers is {:?}", numbers);

    let some_num =Some(3);
    let no_num:Option<i32> = None;

 let ans= no_num.unwrap_or(7);
 println!("Ans is :{:?}", ans);


 let dir = Directions::down;

 match dir {
    Directions::up => println!("Going up"),
    Directions::down => println!("Going down"),
    Directions::left => println!("Going left"),
    Directions::right => println!("Going right"),
}

let id =1;
      let user = find_user(id);

match user{

    Some(name) => println!("Found user: {}", name),
    None => println!("User not found"),
}

match divide(10.0,20.0){
    Ok(result)=>println!("Result: {}", result),
    Err(err)=> println!("Error: {}", err),
}


}


fn divide(a:f32, b: f32) ->Result<f32, String>{
    if b == 0.0 {
       return  Err("Cannot divide by zero".to_string())
    }
    Ok(a/b)
}

fn find_user(id :i32)-> Option<String>{

    if id==1{
       return  Some("Allice".to_string());
    }

    return  None;

}


fn find_even(numbers: Vec<i32>)->i32{
    for num in numbers {
        if num % 2 == 0 {
         return num;
        }
    }
    -1

}
