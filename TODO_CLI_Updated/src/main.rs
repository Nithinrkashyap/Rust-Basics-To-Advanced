use std::collections::HashMap;

fn main() {
    let mut scores: HashMap<String, Vec<String>> = HashMap::new();
    println!("Scores : {:?}", scores);
    scores.insert("Alice".to_string());
}
