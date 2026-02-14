#[derive(Debug)]
struct Person {
    age: u32,
    name: String,
}

impl Person {
    fn new(age: u32, name: String) -> Person {
        return Person { age: age, name: name };
    }

    fn Set_name(&mut self) {
        self.age = 60;
        println!("age is: {:?}", self);
        println!("setnmae")
    }
}

fn main() {
    let mut Person1 = Person::new(12, "NRK".to_string());
    println!("Person is: {:p}", &Person1);
    Person1.Set_name();
    println!("Person age is :{:?}", Person1.age);
}
