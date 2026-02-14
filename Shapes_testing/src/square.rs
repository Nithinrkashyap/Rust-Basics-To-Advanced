// square.rs - Defines the Square struct and its area function.

/// Represents a square with a given side length.
pub struct Square {
    pub side: f64,
}

impl Square {
    /// Calculates the area of the square.
    ///
    /// # Examples
    /// ```
    /// let square = Shapes_testing::Square { side: 5.0 };
    /// assert_eq!(square.area(), 25.0);
    /// ```
    pub fn area(&self) -> f64 {
        self.side * self.side
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_square_area() {
        let square = Square { side: 4.0 };
        assert_eq!(square.area(), 16.0);
    }
}
