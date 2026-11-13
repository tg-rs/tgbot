use serde::{Deserialize, Serialize};

pub(crate) use self::boolean::True;
pub use self::parse_mode::*;

mod boolean;
mod parse_mode;

/// Represents a Telegram Integer type
pub type Integer = i64;

/// Represents a Telegram Float type
pub type Float = f32;

/// Describes the position of a rectangle area on a story media or a TON wallet card..
#[derive(Clone, Debug, Deserialize, derive_more::From, PartialEq, PartialOrd, Serialize)]
pub struct AreaPosition {
    /// The radius of the rectangle corner rounding, as a percentage of the media width.
    pub corner_radius_percentage: Float,
    /// The height of the area's rectangle, as a percentage of the media height.
    pub height_percentage: Float,
    /// The clockwise rotation angle of the rectangle, in degrees; 0-360.
    pub rotation_angle: Float,
    /// The width of the area's rectangle, as a percentage of the media width.
    pub width_percentage: Float,
    /// The abscissa of the area's center, as a percentage of the media width.
    pub x_percentage: Float,
    /// The ordinate of the area's center, as a percentage of the media height.
    pub y_percentage: Float,
}

/// Describes an amount of Telegram Stars.
#[serde_with::skip_serializing_none]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, PartialOrd, Serialize)]
pub struct StarAmount {
    /// Integer amount of Telegram Stars, rounded to 0; can be negative.
    pub amount: Integer,
    /// The number of 1/1000000000 shares of Telegram Stars;
    /// from -999999999 to 999999999;
    /// can be negative if and only if amount is non-positive
    pub nanostar_amount: Option<Integer>,
}
