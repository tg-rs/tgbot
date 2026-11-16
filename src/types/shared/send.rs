use serde::Serialize;

use crate::types::{ChatId, EphemeralMessageParameters};

/// Represents a send target.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Serialize)]
pub struct SendTarget {
    chat_id: Option<ChatId>,
    ephemeral_message_parameters: Option<EphemeralMessageParameters>,
}

impl SendTarget {
    /// Creates a new `SendTarget`.
    ///
    /// # Arguments
    ///
    /// * `value` - Identifier of the callback query.
    pub fn callback_query<T>(value: T) -> Self
    where
        T: Into<String>,
    {
        Self {
            chat_id: None,
            ephemeral_message_parameters: Some(EphemeralMessageParameters::default().with_callback_query_id(value)),
        }
    }
}

impl<T> From<T> for SendTarget
where
    T: Into<ChatId>,
{
    fn from(value: T) -> Self {
        Self {
            chat_id: Some(value.into()),
            ephemeral_message_parameters: None,
        }
    }
}

impl From<(ChatId, EphemeralMessageParameters)> for SendTarget {
    fn from((chat_id, parameters): (ChatId, EphemeralMessageParameters)) -> Self {
        Self {
            chat_id: Some(chat_id),
            ephemeral_message_parameters: Some(parameters),
        }
    }
}
