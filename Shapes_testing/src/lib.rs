// lib.rs - This is the main library file where modules are imported and re-exported.

// Importing the modules
pub mod circle;
pub mod rectangle;
pub mod square;

// Re-exporting the structs to make them accessible from outside
pub use circle::Circle;
pub use rectangle::Rectangle;
pub use square::Square;
