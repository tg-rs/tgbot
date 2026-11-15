use serde::{Deserialize, Serialize};

use crate::types::{ChatId, InputText, Integer, ParseMode, RichText, TextEntities};

/// Describes reply parameters for the message that is being sent.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct ReplyParameters {
    message_id: Option<Integer>,
    allow_sending_without_reply: Option<bool>,
    chat_id: Option<ChatId>,
    checklist_task_id: Option<Integer>,
    ephemeral_message_id: Option<Integer>,
    poll_option_id: Option<String>,
    #[serde(flatten)]
    quote: Option<ReplyQuote>,
}

impl ReplyParameters {
    /// Sets a new value for the `allow_sending_without_reply` flag.
    ///
    /// # Arguments
    ///
    /// * `value` - Whether the message should be sent even if the specified message to be replied to is not found.
    ///
    /// Can be used only for replies in the same chat and forum topic.
    pub fn with_allow_sending_without_reply(mut self, value: bool) -> Self {
        self.allow_sending_without_reply = Some(value);
        self
    }

    /// Sets a new chat ID.
    ///
    /// # Arguments
    ///
    /// * `value` - If the message to be replied to is from a different chat, unique identifier for the chat.
    pub fn with_chat_id<T>(mut self, value: T) -> Self
    where
        T: Into<ChatId>,
    {
        self.chat_id = Some(value.into());
        self
    }

    /// Sets a new checklist task ID.
    ///
    /// # Arguments
    ///
    /// * `value` - Identifier of the specific checklist task to be replied to.
    pub fn with_checklist_task_id(mut self, value: Integer) -> Self {
        self.checklist_task_id = Some(value);
        self
    }

    /// Sets a new ephemeral message ID.
    ///
    /// # Arguments
    ///
    /// * `value` -  Identifier of the incoming ephemeral message that will be replied to in the current chat.
    ///
    /// A reply to an ephemeral message must itself be an ephemeral message.
    /// An ephemeral message may only be replied to within 15 seconds of being sent.
    /// Required if message ID isn't specified.
    pub fn with_ephemeral_message_id(mut self, value: Integer) -> Self {
        self.ephemeral_message_id = Some(value);
        self
    }

    /// Sets a new message ID.
    ///
    /// # Arguments
    ///
    /// * `message_id` - Identifier of the message that will be replied to
    ///   in the current chat, or in the chat `chat_id` if it is specified.
    ///
    /// Required if ephemeral message ID isn't specified.
    pub fn with_message_id(mut self, value: Integer) -> Self {
        self.message_id = Some(value);
        self
    }

    /// Sets a new poll option ID.
    ///
    /// # Arguments
    ///
    /// * `value` - Persistent identifier of the specific poll option to be replied to.
    pub fn with_poll_option_id<T>(mut self, value: T) -> Self
    where
        T: Into<String>,
    {
        self.poll_option_id = Some(value.into());
        self
    }

    /// Sets a new quote.
    ///
    /// # Arguments
    ///
    /// * `value` - Quoted part of the message to be replied to.
    pub fn with_quote(mut self, value: ReplyQuote) -> Self {
        self.quote = Some(value);
        self
    }
}

/// Quoted part of the message to be replied to.
///
/// The text must contain 0-1024 characters after entities parsing.
///
/// The quote must be an exact substring of the message to be replied to,
/// including `bold`, `italic`, `underline`, `strikethrough`, `spoiler`,
/// `custom_emoji`, and `date_time` entities.
///
/// The message will fail to send if the quote isn't found in the original message.
///
/// Ignored for ephemeral messages.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ReplyQuote {
    #[serde(rename = "quote_position")]
    position: Option<Integer>,
    #[serde(rename = "quote_rich_texts")]
    rich_texts: Option<Vec<RichText>>,
    #[serde(flatten)]
    text: Option<ReplyQuoteText>,
}

impl ReplyQuote {
    /// Creates a new `ReplyQuote`.
    ///
    /// # Arguments
    ///
    /// * `value` - A list of quoted parts of the rich message to be replied to.
    ///
    /// Must contain one element for each quoted text of the message
    /// in the order of their appearance.
    ///
    /// Each of the following is a separate quoted text:
    /// the text of a paragraph, a heading, a preformatted block, a footer,
    /// or a mathematical expression;
    /// the text and the credit of a block quotation or a pull quotation;
    /// the summary of a details block; the caption and each cell of a table;
    /// the text and the credit of a caption of a media block,
    /// a collage, a slideshow, or a map.
    ///
    /// Texts of blocks nested in lists, block quotations, details, collages,
    /// and slideshows are separate quoted texts too.
    ///
    /// The first and the last elements can contain only a part of the corresponding text;
    /// all other elements must contain the whole text.
    ///
    /// Formatting of the quoted parts must be kept,
    /// and rich texts must be nested in the same way
    /// as in the message received from the server.
    ///
    /// Mathematical expressions must be quoted entirely.
    ///
    /// Buttons in RichBlockButtons, anchors and dividers can't be quoted.
    ///
    /// Up to 32 quoted texts with total length up to 1024 characters can be specified.
    ///
    /// Only plain text, RichTextBold, RichTextItalic, RichTextUnderline,
    /// RichTextStrikethrough, RichTextSpoiler, RichTextSubscript, RichTextSuperscript,
    /// RichTextDateTime, RichTextCustomEmoji, RichTextMathematicalExpression,
    /// and arrays of them are kept in the quote;
    /// other rich text types are replaced with their text.
    pub fn rich_texts<T>(value: T) -> Self
    where
        T: IntoIterator<Item = RichText>,
    {
        let value = value.into_iter().collect();
        Self {
            position: None,
            rich_texts: Some(value),
            text: None,
        }
    }

    /// Creates a new `ReplyQuote`.
    ///
    /// # Arguments
    ///
    /// * `value` - Quoted part of the message to be replied to.
    pub fn text<T>(value: T) -> Self
    where
        T: Into<InputText>,
    {
        Self {
            position: None,
            rich_texts: None,
            text: Some(ReplyQuoteText::from(value)),
        }
    }

    /// Sets a new position.
    ///
    /// # Arguments
    ///
    /// * `value` - Position of the quote in the original message in UTF-16 code units.
    ///
    /// For quotes from rich messages,
    /// it is the position in the text formed by joining plain texts
    /// of all quotable texts of the message, separated by line feeds.
    pub fn with_position(mut self, value: Integer) -> Self {
        self.position = Some(value);
        self
    }
}

#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct ReplyQuoteText {
    #[serde(rename = "quote")]
    data: String,
    #[serde(rename = "quote_entities")]
    entities: Option<TextEntities>,
    #[serde(rename = "quote_parse_mode")]
    parse_mode: Option<ParseMode>,
}

impl<T> From<T> for ReplyQuoteText
where
    T: Into<InputText>,
{
    fn from(value: T) -> Self {
        let InputText {
            data,
            entities,
            parse_mode,
        } = value.into();
        Self {
            data,
            entities,
            parse_mode,
        }
    }
}
