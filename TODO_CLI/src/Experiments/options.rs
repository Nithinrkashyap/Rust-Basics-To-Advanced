
fn main(){


    //safe way
   let number:Option<i32>=Some(32);
   let number1:Option<i32>=None;
   println!("number is: {:?}",number);
   println!("number is: {:?}",number1);
  
   match number{
      Some(value) =>println!("{}",value),
      None=>println!("value is null"),

   }
//unsafe
  let n1:Option<i8>=Some(21);
  println!("n1 is {}",n1.unwrap());

  let n2:Option<i32>=None;
//   println!("n2 is {}",n2.unwrap());
   println!("n2 is {}",n2.unwrap_or(22));

   //Basic syntax of map
   //option_value.map(|x| expression)

   let double=n1.map(|x| x*2);
   let double1=n2.map(|x| x*2);
   println!("double: {:?}",double);
   println!("double:{}",double.unwrap());
   println!("double1: {:?}",double1);

   let mut numbers:Vec<i32>=vec![1,2,3];
   println!("numbers are {:?}",numbers);
   

}