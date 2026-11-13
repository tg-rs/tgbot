use serde::{Deserialize, Serialize};

use crate::{
    api::{Method, Payload, PayloadError},
    types::{Chat, ChatId, InputTextCaption, Integer, Message, ReplyMarkup, ReplyParameters, TonWalletCard, User},
};

/// An HTML widget.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Deserialize, PartialEq, PartialOrd, Serialize)]
pub struct Widget {
    /// HTML code of the widget.
    pub html: String,
    /// Data of the widget, which is specific to the message.
    pub chat_data: Option<String>,
    /// Height of the widget in logical pixels;
    /// omitted if the height of the widget isn't fixed.
    pub height: Option<Integer>,
    /// Unique identifier of the shared widget,
    /// which can be used to send the widget again
    /// using the method [`crate::types::SendSharedWidget`];
    /// omitted if the widget isn't shared.
    pub id: Option<String>,
    /// Public data of the widget,
    /// which is available wherever the widget is shown.
    ///
    /// All messages with a shared widget have the same public data.
    pub public_data: Option<String>,
    /// Width of the widget in logical pixels;
    /// omitted if the widget must occupy the whole width of the message bubble.
    pub width: Option<Integer>,
}

/// Represents an incoming query from a widget in a message sent by the bot or via the bot.
///
/// Use [`crate::types::AnswerWidgetQuery`] to answer the query.
///
/// Each user can send at most 5 queries per 5 seconds to the bot from all its widgets.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct WidgetQuery {
    /// Global identifier, uniquely corresponding to the chat
    /// to which the message with the widget was sent.
    pub chat_instance: String,
    /// Data of the query, 1-64 bytes.
    pub data: String,
    /// Sender.
    pub from: User,
    /// Unique identifier for this query.
    pub id: String,
    /// Type of the query.
    #[serde(rename = "type")]
    pub query_type: WidgetQueryType,
    /// Chat with the message containing the widget;
    /// omitted if the widget is in an inline message.
    pub chat: Option<Chat>,
    /// For widgets in inline messages, type of the chat to which the message was sent.
    pub chat_type: Option<WidgetQueryChatType>,
    /// Identifier of the inline message containing the widget.
    pub inline_message_id: Option<String>,
    /// Identifier of the message containing the widget;
    /// omitted if the widget is in an inline message.
    pub message_id: Option<Integer>,
    /// Unique identifier of the shared widget, which sent the query;
    /// omitted if the widget isn't shared.
    pub widget_id: Option<String>,
}

/// Represents the type of the chat to which the widget query was sent.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, PartialOrd)]
#[serde(rename_all = "snake_case")]
pub enum WidgetQueryChatType {
    /// Channel chat.
    Channel,
    /// Group chat.
    Group,
    /// Private chat.
    Private,
    /// For a private chat with the inline query sender.
    Sender,
    /// Supergroup chat.
    Supergroup,
}

/// Describes the type of a query from a widget.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WidgetQueryType {
    /// The query contains data for the bot.
    Data {
        /// Wallet card supplied with the query, if any.
        wallet_card: Option<TonWalletCard>,
    },
    /// The query notifies the bot about
    /// a transaction sent from a TON wallet
    /// of the user who sent the query.
    SentTransaction {
        /// Value of `msg_hash` of the transaction.
        msg_hash: String,
        /// The wallet from which the transaction was sent.
        wallet: WidgetQueryWallet,
    },
    /// The query contains data signed by a TON wallet
    /// of the user who sent the query.
    ///
    /// The data is signed for the domain `bot<bot_id>`,
    /// where `<bot_id>` is the identifier of the bot.
    SignData {
        /// JSON-serialized signed data.
        sign_data: String,
        /// Wallet that signed the data.
        wallet: WidgetQueryWallet,
    },
}

/// Describes a TON wallet of the user, which is used in a query from a widget.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Deserialize, PartialEq, PartialOrd, Serialize)]
pub struct WidgetQueryWallet {
    /// Address of the wallet.
    pub address: String,
    /// Balance of the wallet,
    /// in the smallest units of the cryptocurrency,
    /// as a decimal number.
    pub amount: String,
    /// Hex-encoded public key of the wallet; omitted if unknown.
    pub public_key: Option<String>,
    /// Base64-encoded serialized StateInit of the wallet contract;
    /// omitted if and only if `public_key` is omitted.
    pub state_init: Option<String>,
}

/// Represents an incoming query
/// from a forwarded message with
/// a shared widget created by the bot.
///
/// Use [`crate::types::AnswerWidgetQuery`] to answer the query.
///
/// Each user can send at most 5 queries per 5 seconds
/// to the bot from all its widgets.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct SharedWidgetQuery {
    /// Unique identifier for this query.
    pub id: String,
    /// Sender.
    pub from: User,
    /// Type of the query.
    #[serde(rename = "type")]
    pub query_type: WidgetQueryType,
    /// Data of the query, 1-64 bytes.
    pub data: String,
    /// Unique identifier of the shared widget, which sent the query.
    pub widget_id: String,
}

/// Sends an answer to a query from a widget.
///
/// The query must be answered within 15 seconds.
///
/// The answer is received only by the widget
/// that sent the query and doesn't change data of the widget;
/// use [`crate::types::EditMessageWidgetData`] or
/// [`crate::types::EditSharedWidgetData`] to change it.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Serialize)]
pub struct AnswerWidgetQuery {
    widget_query_id: String,
    data: Option<String>,
}

impl AnswerWidgetQuery {
    /// Creates a new `AnswerWidgetQuery`.
    ///
    /// # Arguments
    ///
    /// * `widget_query_id` - Unique identifier for the query to be answered.
    pub fn new<T>(widget_query_id: T) -> Self
    where
        T: Into<String>,
    {
        Self {
            widget_query_id: widget_query_id.into(),
            data: None,
        }
    }

    /// Sets a new data.
    ///
    /// # Arguments
    ///
    /// * `value` - Data to be returned to the widget, 0-1024 bytes.
    pub fn with_data<T>(mut self, value: T) -> Self
    where
        T: Into<String>,
    {
        self.data = Some(value.into());
        self
    }
}

impl Method for AnswerWidgetQuery {
    type Response = bool;

    fn into_payload(self) -> Result<Payload, PayloadError> {
        Payload::json("answerWidgetQuery", self)
    }
}

/// Edits data of a widget in a message
/// sent by the bot or via the bot (for inline bots).
///
/// Public data of a shared widget can be changed at most once per second.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Serialize)]
pub struct EditMessageWidgetData {
    chat_id: Option<ChatId>,
    message_id: Option<Integer>,
    inline_message_id: Option<String>,
    public_data: Option<String>,
    chat_data: Option<String>,
}

impl EditMessageWidgetData {
    /// Creates a new `EditMessageWidgetData`.
    ///
    /// # Arguments
    ///
    /// * `chat_id` - Unique identifier for the target chat.
    /// * `message_id` - Identifier of the message with the widget.
    pub fn for_chat_message<T>(chat_id: T, message_id: Integer) -> Self
    where
        T: Into<ChatId>,
    {
        Self {
            chat_id: Some(chat_id.into()),
            message_id: Some(message_id),
            inline_message_id: None,
            public_data: None,
            chat_data: None,
        }
    }

    /// Creates a new `EditMessageWidgetData`.
    ///
    /// # Arguments
    ///
    /// * `inline_message_id` - Identifier of the inline message.
    pub fn for_inline_message<T>(inline_message_id: T) -> Self
    where
        T: Into<String>,
    {
        Self {
            chat_id: None,
            message_id: None,
            inline_message_id: Some(inline_message_id.into()),
            public_data: None,
            chat_data: None,
        }
    }

    /// Sets a new public data.
    ///
    /// # Arguments
    ///
    /// * `value` - New public data of the widget, 0-1024 bytes.
    ///
    /// Pass an empty string to remove the public data.
    ///
    /// If omitted, then the public data isn't changed.
    pub fn with_public_data<T>(mut self, value: T) -> Self
    where
        T: Into<String>,
    {
        self.public_data = Some(value.into());
        self
    }

    /// Sets a new chat data.
    ///
    /// # Arguments
    ///
    /// * `value` - New data of the widget, which is specific to the message, 0-1024 bytes.
    ///
    /// Pass an empty string to remove the data.
    ///
    /// If omitted, then the data isn't changed.
    pub fn with_chat_data<T>(mut self, value: T) -> Self
    where
        T: Into<String>,
    {
        self.chat_data = Some(value.into());
        self
    }
}

impl Method for EditMessageWidgetData {
    type Response = bool;

    fn into_payload(self) -> Result<Payload, PayloadError> {
        Payload::json("editMessageWidgetData", self)
    }
}

/// Edit public data of a shared widget created by the bot.
///
/// A shared widget can be edited at most once per second.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Serialize)]
pub struct EditSharedWidgetData {
    widget_id: String,
    public_data: String,
    cache_time: Option<Integer>,
}

impl EditSharedWidgetData {
    /// Creates a new `EditSharedWidgetData`.
    ///
    /// # Arguments
    ///
    /// * `widget_id` - Unique identifier of the shared widget.
    /// * `public_data` - New public data of the widget, 0-1024 bytes.
    ///
    /// Pass an empty string to remove the public data.
    pub fn new<A, B>(widget_id: A, public_data: B) -> Self
    where
        A: Into<String>,
        B: Into<String>,
    {
        Self {
            widget_id: widget_id.into(),
            public_data: public_data.into(),
            cache_time: None,
        }
    }

    /// Sets a new cache time.
    ///
    /// # Arguments
    ///
    /// * `value` - The maximum amount of time in seconds that the public data
    ///   of the widget may be cached client-side, 5-3600.
    ///
    /// If omitted, then the current value is kept, which is 30 by default.
    pub fn with_cache_time(mut self, value: Integer) -> Self {
        self.cache_time = Some(value);
        self
    }
}

impl Method for EditSharedWidgetData {
    type Response = bool;

    fn into_payload(self) -> Result<Payload, PayloadError> {
        Payload::json("editSharedWidgetData", self)
    }
}

/// Sends again a shared widget created by the bot.
///
/// Currently, in the production environment,
/// widgets can be sent only to private chats,
/// and sent widgets automatically have protected content
/// and therefore can't be forwarded.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Serialize)]
pub struct SendSharedWidget {
    chat_id: ChatId,
    widget_id: String,
    allow_paid_broadcast: Option<bool>,
    #[serde(flatten)]
    caption: Option<InputTextCaption>,
    chat_data: Option<String>,
    disable_notification: Option<bool>,
    message_effect_id: Option<String>,
    message_thread_id: Option<Integer>,
    protect_content: Option<bool>,
    reply_markup: Option<ReplyMarkup>,
    reply_parameters: Option<ReplyParameters>,
    show_caption_above_media: Option<bool>,
}

impl SendSharedWidget {
    /// Creates a new `SendSharedWidget`.
    ///
    /// # Arguments
    ///
    /// * `chat_id` - Unique identifier for the target chat.
    /// * `widget_id` - Unique identifier of the shared widget.
    pub fn new<A, B>(chat_id: A, widget_id: B) -> Self
    where
        A: Into<ChatId>,
        B: Into<String>,
    {
        Self {
            chat_id: chat_id.into(),
            widget_id: widget_id.into(),
            allow_paid_broadcast: None,
            caption: None,
            chat_data: None,
            disable_notification: None,
            message_effect_id: None,
            message_thread_id: None,
            protect_content: None,
            reply_markup: None,
            reply_parameters: None,
            show_caption_above_media: None,
        }
    }

    /// Sets a new value for the `allow_paid_broadcast` flag.
    ///
    /// # Arguments
    ///
    /// * `value` - Whether to allow up to 1000 messages per second, ignoring broadcasting limits
    ///   for a fee of 0.1 Telegram Stars per message.
    ///   The relevant Stars will be withdrawn from the bot's balance.
    pub fn with_allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// Sets a new caption.
    ///
    /// # Arguments
    ///
    /// * `value` - Widget caption, 0-1024 characters after entities parsing.
    pub fn with_caption<T>(mut self, value: T) -> Self
    where
        T: Into<InputTextCaption>,
    {
        self.caption = Some(value.into());
        self
    }

    /// Sets a new chat data.
    ///
    /// # Arguments
    ///
    /// * `value` - Data of the widget, which is specific to the message, 0-1024 bytes.
    pub fn with_chat_data<T>(mut self, value: T) -> Self
    where
        T: Into<String>,
    {
        self.chat_data = Some(value.into());
        self
    }

    /// Sets a new value for the `disable_notification` flag.
    ///
    /// # Arguments
    ///
    /// * `value` - Indicates whether to send the message silently or not;
    ///   a user will receive a notification without sound.
    pub fn with_disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// Sets a new message effect ID.
    ///
    /// # Arguments
    ///
    /// * `value` - Unique identifier of the message effect to be added to the message; for private chats only.
    pub fn with_message_effect_id<T>(mut self, value: T) -> Self
    where
        T: Into<String>,
    {
        self.message_effect_id = Some(value.into());
        self
    }

    /// Sets a new message thread ID.
    ///
    /// # Arguments
    ///
    /// * `value` - Unique identifier of the target message thread;
    ///   for forum supergroups and private chats of bots with forum topic mode enabled only.
    pub fn with_message_thread_id(mut self, value: Integer) -> Self {
        self.message_thread_id = Some(value);
        self
    }

    /// Sets a new value for the `protect_content` flag.
    ///
    /// # Arguments
    ///
    /// * `value` - Indicates whether to protect the contents
    ///   of the sent message from forwarding and saving.
    pub fn with_protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// Sets a new reply markup.
    ///
    /// # Arguments
    ///
    /// * `value` - Reply markup.
    pub fn with_reply_markup<T>(mut self, value: T) -> Self
    where
        T: Into<ReplyMarkup>,
    {
        self.reply_markup = Some(value.into());
        self
    }

    /// Sets new reply parameters.
    ///
    /// # Arguments
    ///
    /// * `value` - Description of the message to reply to.
    pub fn with_reply_parameters(mut self, value: ReplyParameters) -> Self {
        self.reply_parameters = Some(value);
        self
    }

    /// Sets a new value for the `show_caption_above_media` flag.
    ///
    /// # Arguments
    ///
    /// * `value` - Whether the caption must be shown above the message media;
    ///   ignored if a new caption isn't specified.
    pub fn with_show_caption_above_media(mut self, value: bool) -> Self {
        self.show_caption_above_media = Some(value);
        self
    }
}

impl Method for SendSharedWidget {
    type Response = Message;

    fn into_payload(self) -> Result<Payload, PayloadError> {
        Payload::json("sendSharedWidget", self)
    }
}

/// Sends a message with an HTML widget.
///
/// Currently, in the production environment,
/// widgets can be sent only to private chats,
/// and sent widgets automatically have protected content
/// and therefore can't be forwarded.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Serialize)]
pub struct SendWidget {
    chat_id: ChatId,
    html: String,
    allow_paid_broadcast: Option<bool>,
    allow_queries: Option<bool>,
    #[serde(flatten)]
    caption: Option<InputTextCaption>,
    chat_data: Option<String>,
    disable_notification: Option<bool>,
    height: Option<Integer>,
    is_shared: Option<bool>,
    message_effect_id: Option<String>,
    message_thread_id: Option<Integer>,
    protect_content: Option<bool>,
    public_data: Option<String>,
    reply_markup: Option<ReplyMarkup>,
    reply_parameters: Option<ReplyParameters>,
    show_caption_above_media: Option<bool>,
    width: Option<Integer>,
}

impl SendWidget {
    /// Creates a new `SendWidget`.
    ///
    /// # Arguments
    ///
    /// * `chat_id` - Unique identifier for the target chat.
    /// * `html` - HTML code of the widget, 1-32768 bytes.
    ///
    /// The code must not exceed 4096 bytes when compressed by zlib
    /// with the maximum compression level.
    pub fn new<A, B>(chat_id: A, html: B) -> Self
    where
        A: Into<ChatId>,
        B: Into<String>,
    {
        Self {
            chat_id: chat_id.into(),
            html: html.into(),
            allow_paid_broadcast: None,
            allow_queries: None,
            caption: None,
            chat_data: None,
            disable_notification: None,
            height: None,
            is_shared: None,
            message_effect_id: None,
            message_thread_id: None,
            protect_content: None,
            public_data: None,
            reply_markup: None,
            reply_parameters: None,
            show_caption_above_media: None,
            width: None,
        }
    }

    /// Sets a new value for the `allow_paid_broadcast` flag.
    ///
    /// # Arguments
    ///
    /// * `value` - Whether to allow up to 1000 messages per second, ignoring broadcasting limits
    ///   for a fee of 0.1 Telegram Stars per message.
    ///   The relevant Stars will be withdrawn from the bot's balance.
    pub fn with_allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// Sets a new value for the `allow_queries` flag.
    ///
    /// # Arguments
    ///
    /// * `value` - Whether to allow the widget to send queries to the bot.
    pub fn with_allow_queries(mut self, value: bool) -> Self {
        self.allow_queries = Some(value);
        self
    }

    /// Sets a new caption.
    ///
    /// # Arguments
    ///
    /// * `value` - Widget caption, 0-1024 characters after entities parsing.
    pub fn with_caption<T>(mut self, value: T) -> Self
    where
        T: Into<InputTextCaption>,
    {
        self.caption = Some(value.into());
        self
    }

    /// Sets a new chat data.
    ///
    /// # Arguments
    ///
    /// * `value` - Data of the widget, which is specific to the message, 0-1024 bytes.
    pub fn with_chat_data<T>(mut self, value: T) -> Self
    where
        T: Into<String>,
    {
        self.chat_data = Some(value.into());
        self
    }

    /// Sets a new value for the `disable_notification` flag.
    ///
    /// # Arguments
    ///
    /// * `value` - Indicates whether to send the message silently or not;
    ///   a user will receive a notification without sound.
    pub fn with_disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// Sets a new height.
    ///
    /// # Arguments
    ///
    /// * `value` - Height of the widget in logical pixels.
    ///
    /// Omit if the height of the widget isn't fixed.
    ///
    /// The height is clamped by the app to the range 50-600.
    pub fn with_height(mut self, value: Integer) -> Self {
        self.height = Some(value);
        self
    }

    /// Sets a new value for the `is_shared` flag.
    ///
    /// # Arguments
    ///
    /// * `value` - Whether to create a shared widget,
    ///   which can be sent again using the method [`crate::types::SendSharedWidget`].
    pub fn with_is_shared(mut self, value: bool) -> Self {
        self.is_shared = Some(value);
        self
    }

    /// Sets a new message effect ID.
    ///
    /// # Arguments
    ///
    /// * `value` - Unique identifier of the message effect to be added to the message; for private chats only.
    pub fn with_message_effect_id<T>(mut self, value: T) -> Self
    where
        T: Into<String>,
    {
        self.message_effect_id = Some(value.into());
        self
    }

    /// Sets a new message thread ID.
    ///
    /// # Arguments
    ///
    /// * `value` - Unique identifier of the target message thread;
    ///   for forum supergroups and private chats of bots with forum topic mode enabled only.
    pub fn with_message_thread_id(mut self, value: Integer) -> Self {
        self.message_thread_id = Some(value);
        self
    }

    /// Sets a new value for the `protect_content` flag.
    ///
    /// # Arguments
    ///
    /// * `value` - Indicates whether to protect the contents
    ///   of the sent message from forwarding and saving.
    pub fn with_protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// Sets a new public data.
    ///
    /// # Arguments
    ///
    /// * `value` - Public data of the widget, 0-1024 bytes,
    ///   which will be available wherever the widget is shown.
    ///
    /// If the widget is shared, then all messages with it will have the same public data.
    pub fn with_public_data(mut self, value: impl Into<String>) -> Self {
        self.public_data = Some(value.into());
        self
    }

    /// Sets a new reply markup.
    ///
    /// # Arguments
    ///
    /// * `value` - Reply markup.
    pub fn with_reply_markup<T>(mut self, value: T) -> Self
    where
        T: Into<ReplyMarkup>,
    {
        self.reply_markup = Some(value.into());
        self
    }

    /// Sets new reply parameters.
    ///
    /// # Arguments
    ///
    /// * `value` - Description of the message to reply to.
    pub fn with_reply_parameters(mut self, value: ReplyParameters) -> Self {
        self.reply_parameters = Some(value);
        self
    }

    /// Sets a new value for the `show_caption_above_media` flag.
    ///
    /// # Arguments
    ///
    /// * `value` - Whether the caption must be shown above the message media;
    ///   ignored if a new caption isn't specified.
    pub fn with_show_caption_above_media(mut self, value: bool) -> Self {
        self.show_caption_above_media = Some(value);
        self
    }

    /// Sets a new width.
    ///
    /// # Arguments
    ///
    /// * `value` - Width of the widget in logical pixels.
    ///
    /// Omit if the widget must occupy the whole width of the message bubble.
    ///
    /// The width is clamped by the app to the range from 200
    /// to the maximum width of the message bubble.
    pub fn with_width(mut self, value: Integer) -> Self {
        self.width = Some(value);
        self
    }
}

impl Method for SendWidget {
    type Response = Message;

    fn into_payload(self) -> Result<Payload, PayloadError> {
        Payload::json("sendWidget", self)
    }
}
