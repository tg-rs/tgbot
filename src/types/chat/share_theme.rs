use serde::{Deserialize, Serialize};

use crate::{
    api::{Method, Payload, PayloadError},
    types::{EmojiType, Integer, UniqueGift, UniqueGiftBackdropColors},
};

/// Describes the theme of the screen for sharing a link to a user or a chat.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ChatShareTheme {
    /// The theme with emoji placed on a background.
    Emoji {
        /// The emoji; 0-6 regular or custom emoji
        emojis: Vec<EmojiType>,
        /// Identifier of the backdrop used as the background.
        ///
        /// Omitted if the default background is used.
        ///
        /// Use [`crate::types::GetChatShareThemeBackdrops`]
        /// to get details about the backdrop.
        background_backdrop_id: Option<Integer>,
    },
    /// The theme based on a unique gift owned by the user or the chat.
    UniqueGift {
        /// The gift.
        gift: Box<UniqueGift>,
    },
}

/// Describes a backdrop,
/// which can be used as the background
/// of a theme of the screen for sharing a link to a user or a chat.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ChatShareThemeBackdrop {
    /// Unique identifier of the backdrop.
    pub id: Integer,
    /// Name of the backdrop.
    pub name: String,
    /// Colors of the backdrop.
    pub colors: UniqueGiftBackdropColors,
}

/// Contains a list of backdrops,
/// which can be used as the background
/// of a theme of the screen for sharing a link to a user or a chat.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ChatShareThemeBackdrops {
    /// The list of backdrops.
    pub backdrops: Vec<ChatShareThemeBackdrop>,
}

/// Fetches the backdrops available for chat share themes.
#[derive(Clone, Copy, Debug, Default, Serialize)]
pub struct GetChatShareThemeBackdrops;

impl Method for GetChatShareThemeBackdrops {
    type Response = ChatShareThemeBackdrops;

    fn into_payload(self) -> Result<Payload, PayloadError> {
        Payload::empty("getChatShareThemeBackdrops")
    }
}
