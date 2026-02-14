// circle.rs - Defines the Circle struct and its area function.

use std::f64::consts::PI;

/// Represents a circle with a given radius.
pub struct Circle {
    pub radius: f64,
}

impl Circle {
    /// Calculates the area of the circle.
    ///
    /// # Examples
    /// ```
    /// let circle = Shapes_testing::Circle { radius: 3.0 };
    /// assert!((circle.area() - 28.274333).abs() < 1e-6);
    /// ```
    pub fn area(&self) -> f64 {
        PI * self.radius * self.radius
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_circle_area() {
        let circle = Circle { radius: 2.0 };
        assert!((circle.area() - 12.56637).abs() < 1e-6);
    }
}
