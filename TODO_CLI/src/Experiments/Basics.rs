fn main() {
    let x = 10;

    println!("x is :{}", x);

    let mut y = 20;
    y = 30;
    println!("y is :{}", y);

    //shadowing
    let x1 = 1;
    let x1 = x1 + 1;
    println!("x1 is {}", x1);

    let a = 10;
    {
        let a = a * 2;
        println!("a is {}", a);
    }
    println!("a is {}", a);

    let a1: isize = 10;
    println!("a1 is :{}", a1);
    let letter: char = 'R';
    let emoji: char = '🔥';

    println!("letter and emoji is {} {}", letter, emoji);

    let numbers: [i8; 3] = [10, 20, 30];
    println!("numbers: {} ", numbers[0]);

    for i in 1..5 {
        println!("i is {}", i);
    }
    

    for i in 1..=5 {
        println!("i is {}", i);
    }

    for i in (1..=5).rev() {
        println!("i is {}", i);
    }

    for i in numbers.iter() {
        println!("items in numbers: {}", i);
    }

    let items = vec!["A", "B", "C"];
    for (index, item) in numbers.iter().enumerate() {
        println!("item:{} at index :{}", item, index);
    }

    for i in (1..5).step_by(3) {
        println!("i is :{}", i);
    }

    let mut numbers1: Vec<i32> = vec![1, 2, 3];
    numbers1.push(2);
    for i in numbers1.iter() {
        println!("i is {}", i);
    }
}
