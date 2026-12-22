//! Defiant's math. In S1 only a sliver: a color, a size in device pixels, and
//! two safe number conversions. Vectors, matrices (glam) and the rest come in S3.

pub mod num;

mod color;
mod size;

pub use color::Color;
pub use size::PixelSize;
