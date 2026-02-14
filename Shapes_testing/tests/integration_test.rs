// tests/integration_test.rs - Integration test for the shape_calculator library.

use Shapes_testing::{Circle, Rectangle, Square};

#[test]
fn test_area_functions() {
    let square = Square { side: 5.0 };
    assert_eq!(square.area(), 25.0);

    let rectangle = Rectangle {
        width: 3.0,
        height: 4.0,
    };
    assert_eq!(rectangle.area(), 12.0);

    let circle = Circle { radius: 3.0 };
    assert!((circle.area() - 28.274333).abs() < 1e-6);
}
