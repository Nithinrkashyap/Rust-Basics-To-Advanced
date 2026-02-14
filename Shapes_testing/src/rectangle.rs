// rectangle.rs - Defines the Rectangle struct and its area function.

/// Represents a rectangle with a given width and height.
pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

impl Rectangle {
    /// Calculates the area of the rectangle.
    ///
    /// # Examples
    /// ```
    /// let rectangle = Shapes_testing::Rectangle { width: 3.0, height: 4.0 };
    /// assert_eq!(rectangle.area(), 12.0);
    /// ```
    pub fn area(&self) -> f64 {
        self.width * self.height
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rectangle_area() {
        let rectangle = Rectangle {
            width: 3.0,
            height: 4.0,
        };
        assert_eq!(rectangle.area(), 12.0);
    }
}
