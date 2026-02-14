use validator_macro::validate;

#[derive(Debug)]
struct User {
    name: String,
    age: u32,
}

impl User {
    #[validate]
    fn validate(&self) {
        //Additional Block
        println!("This is the Block validate");
    }
}

fn main() {
    let user = User {
        name: "Nithin".to_string(),
        age: 22,
    };

    user.validate();
}
