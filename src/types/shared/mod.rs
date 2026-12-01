use serde::{Deserialize, Serialize};

pub(crate) use self::boolean::True;
pub use self::{parse_mode::*, send::*};

mod boolean;
mod parse_mode;
mod send;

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

/// Mode in which the bot receives callback queries
/// from buttons in messages sent by the bot.
#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CallbackQueryMode {
    /// The field `inline_message_id` is used
    /// instead of the field `message`
    /// if the message is inaccessible to the bot;
    /// the field message can still contain
    /// an inaccessible message if the message has just been deleted
    Auto,
    /// The field `message` is always used
    /// and contains an `InaccessibleMessage`
    /// if the message is inaccessible to the bot.
    Default,
    /// The field `inline_message_id` is always used instead of the field message.
    Inline,
}

/// Describes an emoji.
#[derive(Clone, Debug, Deserialize, PartialEq, PartialOrd, Serialize)]
#[serde(from = "RawEmojiType", into = "RawEmojiType")]
pub enum EmojiType {
    /// Identifier of the custom emoji.
    ///
    /// Use [`crate::types::GetCustomEmojiStickers`]
    /// to get full information about the sticker.
    CustomEmoji(String),
    /// A regular emoji.
    Emoji(String),
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum RawEmojiType {
    CustomEmoji { custom_emoji_id: String },
    Emoji { emoji: String },
}

impl From<EmojiType> for RawEmojiType {
    fn from(value: EmojiType) -> Self {
        match value {
            EmojiType::CustomEmoji(custom_emoji_id) => Self::CustomEmoji { custom_emoji_id },
            EmojiType::Emoji(emoji) => Self::Emoji { emoji },
        }
    }
}

impl From<RawEmojiType> for EmojiType {
    fn from(value: RawEmojiType) -> Self {
        match value {
            RawEmojiType::CustomEmoji { custom_emoji_id } => Self::CustomEmoji(custom_emoji_id),
            RawEmojiType::Emoji { emoji } => Self::Emoji(emoji),
        }
    }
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
