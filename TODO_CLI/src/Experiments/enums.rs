enum Shape {
    Circle(f64), // A Circle variant that holds a radius
    Rectangle(f64, f64), // A Rectangle variant that holds width and height
    Square(f64), // A Square variant that holds side length
}

fn main() {
    let circle = Shape::Circle(10.0); // Creating a Circle variant with radius 10.0
    let rectangle = Shape::Rectangle(5.0, 10.0); // Creating a Rectangle variant
    let square = Shape::Square(4.0); // Creating a Square variant

    // Matching on the enum to print the shape details
    match circle {
        Shape::Circle(radius) => println!("Circle with radius: {}", radius),
        Shape::Rectangle(width, height) =>
            println!("Rectangle with width: {}, height: {}", width, height),
        Shape::Square(side) => println!("Square with side: {}", side),
    }

    match rectangle {
        Shape::Circle(radius) => println!("Circle with radius: {}", radius),
        Shape::Rectangle(width, height) =>
            println!("Rectangle with width: {}, height: {}", width, height),
        Shape::Square(side) => println!("Square with side: {}", side),
    }

    match square {
        Shape::Circle(radius) => println!("Circle with radius: {}", radius),
        Shape::Rectangle(width, height) =>
            println!("Rectangle with width: {}, height: {}", width, height),
        Shape::Square(side) => println!("Square with side: {}", side),
    }
}
