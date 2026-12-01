use std::{error::Error, fmt};

use serde::{Deserialize, Serialize};

use crate::{
    api::{Form, Method, Payload, PayloadError, WriteForm},
    types::{
        CallbackQueryMode,
        ChatAdministratorRights,
        ChatId,
        InputProfilePhoto,
        InputProfilePhotoData,
        Integer,
        StarAmount,
        User,
    },
};

/// Represents information about a bot returned in [`GetBot`].
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Deserialize, PartialEq, PartialOrd, Serialize)]
pub struct Bot {
    /// The first name of the bot.
    pub first_name: String,
    /// The unique identifier for the bot.
    pub id: Integer,
    /// Whether the bot allows users to create and delete topics in private chats.
    pub allows_users_to_create_topics: bool,
    /// Whether the bot can be connected to a Telegram Business account to receive its messages.
    pub can_connect_to_business: bool,
    /// Indicates whether the bot can be invited to groups.
    pub can_join_groups: bool,
    /// Whether other bots can be created to be controlled by the bot.
    pub can_manage_bots: bool,
    /// Indicates whether privacy mode is disabled, allowing the bot to read all group messages.
    pub can_read_all_group_messages: bool,
    /// Indicates whether the bot has a main Web App.
    pub has_main_web_app: bool,
    /// Indicates whether the bot has forum topic mode enabled in private chats.
    pub has_topics_enabled: bool,
    /// Indicates whether topics in private chats with the bot are shown in a sidebar.
    pub has_topic_sidebar: bool,
    /// True, if the bot requests the location of the user with every inline query
    pub needs_inline_query_location: bool,
    /// Indicates whether the bot supports guest queries from chats it is not a member of.
    pub supports_guest_queries: bool,
    /// Indicates whether the bot supports inline queries.
    pub supports_inline_queries: bool,
    /// Indicates whether the bot supports join request queries and can be assigned to process them.
    pub supports_join_request_queries: bool,
    /// The list of all active usernames of the bot.
    pub active_usernames: Option<Vec<String>>,
    /// Placeholder for inline queries,
    /// which is shown in the input field after the bot's username;
    /// omitted if the default placeholder is used.
    pub inline_query_placeholder: Option<String>,
    /// The username of the bot.
    pub username: Option<String>,
}

/// Represents the access settings of a bot.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct BotAccessSettings {
    /// Whether only selected users can access the bot.
    ///
    /// The bot's owner can always access it.
    pub is_access_restricted: bool,
    /// The list of other users who have access to the bot if the access is restricted.
    pub added_users: Option<Vec<User>>,
}

/// Represents a command of a bot.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct BotCommand {
    #[serde(rename = "command")]
    name: String,
    description: String,
    is_ephemeral: Option<bool>,
}

impl BotCommand {
    const MIN_NAME_LEN: usize = 1;
    const MAX_NAME_LEN: usize = 32;
    const MIN_DESCRIPTION_LEN: usize = 3;
    const MAX_DESCRIPTION_LEN: usize = 256;

    /// Creates a new `BotCommand`.
    ///
    /// # Arguments
    ///
    /// * `name` - The name of the command; 1-32 characters;
    ///   can contain only lowercase English letters, digits and underscores.
    /// * `description` - The description of the command; 3-256 characters.
    pub fn new<C, D>(name: C, description: D) -> Result<Self, BotCommandError>
    where
        C: Into<String>,
        D: Into<String>,
    {
        let name = name.into();
        let description = description.into();
        let name_len = name.len();
        let description_len = description.len();
        if !(Self::MIN_NAME_LEN..=Self::MAX_NAME_LEN).contains(&name_len) {
            Err(BotCommandError::BadNameLen(name_len))
        } else if !(Self::MIN_DESCRIPTION_LEN..=Self::MAX_DESCRIPTION_LEN).contains(&description_len) {
            Err(BotCommandError::BadDescriptionLen(description_len))
        } else {
            Ok(Self {
                name,
                description,
                is_ephemeral: None,
            })
        }
    }

    /// Returns the name of the command.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Sets a new name for the command.
    ///
    /// # Arguments
    ///
    /// * `value` - The new name.
    pub fn with_name<T>(mut self, value: T) -> Self
    where
        T: Into<String>,
    {
        self.name = value.into();
        self
    }

    /// Returns the description of the command.
    pub fn description(&self) -> &str {
        &self.description
    }

    /// Sets a new description for the command.
    ///
    /// # Arguments
    ///
    /// * `value` - The new description.
    pub fn with_description<T>(mut self, value: T) -> Self
    where
        T: Into<String>,
    {
        self.description = value.into();
        self
    }

    /// Whether the command sends an ephemeral message,
    /// which can be seen only by the sender of the message and the bot.
    pub fn is_ephemeral(&self) -> Option<bool> {
        self.is_ephemeral
    }

    /// Sets a new value for the `is_ephemeral` flag.
    ///
    /// # Arguments
    ///
    /// * `value` - Whether the command sends an ephemeral message,
    ///   which can be seen only by the sender of the message and the bot.
    pub fn with_is_ephemeral(mut self, value: bool) -> Self {
        self.is_ephemeral = Some(value);
        self
    }
}

/// Represents an error that can occur when creating a new [`BotCommand`].
#[derive(Debug)]
pub enum BotCommandError {
    /// The provided name has an invalid length.
    BadNameLen(usize),
    /// The provided description has an invalid length.
    BadDescriptionLen(usize),
}

impl Error for BotCommandError {}

impl fmt::Display for BotCommandError {
    fn fmt(&self, out: &mut fmt::Formatter) -> fmt::Result {
        use self::BotCommandError::*;
        match self {
            BadNameLen(len) => write!(
                out,
                "command name can have a length of {} up to {} characters, got {}",
                BotCommand::MIN_NAME_LEN,
                BotCommand::MAX_NAME_LEN,
                len
            ),
            BadDescriptionLen(len) => write!(
                out,
                "command description can have a length of {} up to {} characters, got {}",
                BotCommand::MIN_DESCRIPTION_LEN,
                BotCommand::MAX_DESCRIPTION_LEN,
                len
            ),
        }
    }
}

/// Represents a scope to which bot commands are applied.
#[derive(Clone, Debug, Deserialize, PartialEq, PartialOrd, Serialize)]
#[serde(tag = "type")]
#[serde(rename_all = "snake_case")]
pub enum BotCommandScope {
    /// All group and supergroup chat administrators.
    AllChatAdministrators,
    /// All group and supergroup chats.
    AllGroupChats,
    /// All private chats.
    AllPrivateChats,
    /// A specific chat.
    Chat {
        /// Unique identifier of the target chat.
        chat_id: ChatId,
    },
    /// All administrators of a specific group or supergroup chat.
    ChatAdministrators {
        /// Unique identifier of the target chat.
        chat_id: ChatId,
    },
    /// A specific member of a group or supergroup chat.
    ChatMember {
        /// Unique identifier of the target chat.
        chat_id: ChatId,
        /// Unique identifier of the target user.
        user_id: Integer,
    },
    /// Default scope.
    ///
    /// Default commands are used if no commands with a narrower scope are specified for a user.
    Default,
}

impl BotCommandScope {
    /// Creates a new `BotCommandScope` covering a specific chat.
    ///
    /// # Arguments
    ///
    /// * `value` - Chat ID.
    pub fn chat<T>(value: T) -> Self
    where
        T: Into<ChatId>,
    {
        Self::Chat { chat_id: value.into() }
    }

    /// Creates a new `BotCommandScope` covering all administrators
    /// of a specific group or supergroup chat.
    ///
    /// # Arguments
    ///
    /// * `value` - Chat ID.
    pub fn chat_administrators<T>(value: T) -> Self
    where
        T: Into<ChatId>,
    {
        Self::ChatAdministrators { chat_id: value.into() }
    }

    /// Creates a new `BotCommandScope` covering a specific member of a group or supergroup chat.
    ///
    /// # Arguments
    ///
    /// * `chat_id` - Chat ID.
    /// * `user_id` - User ID.
    pub fn chat_member<A>(chat_id: A, user_id: Integer) -> Self
    where
        A: Into<ChatId>,
    {
        Self::ChatMember {
            chat_id: chat_id.into(),
            user_id,
        }
    }
}

/// Represents a description of a bot.
#[derive(Clone, Debug, Deserialize, PartialEq, PartialOrd, Serialize)]
pub struct BotDescription {
    /// The description of the bot.
    pub description: String,
}

/// Represents a name of a bot.
#[derive(Clone, Debug, Deserialize, PartialEq, PartialOrd, Serialize)]
pub struct BotName {
    /// The name of the bot.
    pub name: String,
}

/// Represents a short description of a bot.
#[derive(Clone, Debug, Deserialize, PartialEq, PartialOrd, Serialize)]
pub struct BotShortDescription {
    /// The short description of the bot.
    pub short_description: String,
}

/// Represents a state of a user payment subscription toward the current bot.
#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BotSubscriptionState {
    /// The user re-enabled a previously canceled subscription.
    Active,
    /// The user canceled the subscription.
    Canceled,
    /// Payment for the subscription failed.
    Failed,
}

/// Contains information about changes to a user payment subscription toward the current bot.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct BotSubscriptionUpdated {
    /// Bot-specified invoice payload.
    pub invoice_payload: String,
    /// The new state of the subscription.
    pub state: BotSubscriptionState,
    /// User who subscribed for payments toward the bot.
    pub user: User,
}

/// Contains information about the creation, token update,
/// or owner update of a bot that is managed by the current bot.
#[derive(Clone, Debug, Deserialize, PartialEq, PartialOrd, Serialize)]
pub struct ManagedBotUpdated {
    /// Information about the bot.
    pub bot: User,
    /// User that created the bot.
    pub user: User,
}

/// Closes a bot instance before moving it from one local server to another.
///
/// You need to delete the webhook before calling this method to ensure
/// that the bot isn't launched again after server restart.
///
/// The method will return error 429 in the first 10 minutes after the bot is launched.
#[derive(Clone, Copy, Debug)]
pub struct Close;

impl Method for Close {
    type Response = bool;

    fn into_payload(self) -> Result<Payload, PayloadError> {
        Payload::empty("close")
    }
}

/// Deletes a list of a bot commands of a given scope and user language.
///
/// After deletion, higher level commands will be shown to affected users.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Default, Serialize)]
pub struct DeleteBotCommands {
    language_code: Option<String>,
    scope: Option<BotCommandScope>,
}

impl DeleteBotCommands {
    /// Sets a new language code.
    ///
    /// # Arguments
    ///
    /// * `value` - Two-letter ISO 639-1 language code or an empty string.
    pub fn with_language_code<T>(mut self, value: T) -> Self
    where
        T: Into<String>,
    {
        self.language_code = Some(value.into());
        self
    }

    /// Sets a new scope of users.
    ///
    /// # Arguments
    ///
    /// * `value` - Scope; default - [`BotCommandScope::Default`].
    pub fn with_scope(mut self, value: BotCommandScope) -> Self {
        self.scope = Some(value);
        self
    }
}

impl Method for DeleteBotCommands {
    type Response = bool;

    fn into_payload(self) -> Result<Payload, PayloadError> {
        Payload::json("deleteMyCommands", self)
    }
}

/// Returns basic information about a bot.
#[derive(Clone, Copy, Debug)]
pub struct GetBot;

impl Method for GetBot {
    type Response = Bot;

    fn into_payload(self) -> Result<Payload, PayloadError> {
        Payload::empty("getMe")
    }
}

/// Returns the current list of bot commands.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Default, Serialize)]
pub struct GetBotCommands {
    language_code: Option<String>,
    scope: Option<BotCommandScope>,
}

impl GetBotCommands {
    /// Sets a new language code.
    ///
    /// # Arguments
    ///
    /// * `value` - Two-letter ISO 639-1 language code or an empty string.
    pub fn with_language_code<T>(mut self, value: T) -> Self
    where
        T: Into<String>,
    {
        self.language_code = Some(value.into());
        self
    }

    /// Sets a new scope.
    ///
    /// # Arguments
    ///
    /// * `value` - Scope of users; default - [`BotCommandScope::Default`].
    pub fn with_scope(mut self, value: BotCommandScope) -> Self {
        self.scope = Some(value);
        self
    }
}

impl Method for GetBotCommands {
    type Response = Vec<BotCommand>;

    fn into_payload(self) -> Result<Payload, PayloadError> {
        Payload::json("getMyCommands", self)
    }
}

/// Returns the current default administrator rights of a bot.
#[serde_with::skip_serializing_none]
#[derive(Clone, Copy, Debug, Default, Serialize)]
pub struct GetBotDefaultAdministratorRights {
    for_channels: Option<bool>,
}

impl GetBotDefaultAdministratorRights {
    /// Sets a new value of a `for_channels` flag.
    ///
    /// # Arguments
    ///
    /// * `value` - For channels - `true`; for groups and supergroups - `false`.
    pub fn with_for_channels(mut self, value: bool) -> Self {
        self.for_channels = Some(value);
        self
    }
}

impl Method for GetBotDefaultAdministratorRights {
    type Response = ChatAdministratorRights;

    fn into_payload(self) -> Result<Payload, PayloadError> {
        Payload::json("getMyDefaultAdministratorRights", self)
    }
}

/// Returns the current description of a bot for a given user language.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Default, Serialize)]
pub struct GetBotDescription {
    language_code: Option<String>,
}

impl GetBotDescription {
    /// Sets a new language code.
    ///
    /// # Arguments
    ///
    /// * `value` - Two-letter ISO 639-1 language code or an empty string.
    pub fn with_language_code<T>(mut self, value: T) -> Self
    where
        T: Into<String>,
    {
        self.language_code = Some(value.into());
        self
    }
}

impl Method for GetBotDescription {
    type Response = BotDescription;

    fn into_payload(self) -> Result<Payload, PayloadError> {
        Payload::json("getMyDescription", self)
    }
}

/// Returns the current name of a bot for a given user language.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Default, Serialize)]
pub struct GetBotName {
    language_code: Option<String>,
}

impl GetBotName {
    /// Sets a new language code.
    ///
    /// # Arguments
    ///
    /// * `value` - Two-letter ISO 639-1 language code or an empty string.
    pub fn with_language_code<T>(mut self, value: T) -> Self
    where
        T: Into<String>,
    {
        self.language_code = Some(value.into());
        self
    }
}

impl Method for GetBotName {
    type Response = BotName;

    fn into_payload(self) -> Result<Payload, PayloadError> {
        Payload::json("getMyName", self)
    }
}

/// Returns the current short description of a bot for a given user language.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Default, Serialize)]
pub struct GetBotShortDescription {
    language_code: Option<String>,
}

impl GetBotShortDescription {
    /// Sets a new language code.
    ///
    /// # Arguments
    ///
    /// * `value` - Two-letter ISO 639-1 language code or an empty string.
    pub fn with_language_code<T>(mut self, value: T) -> Self
    where
        T: Into<String>,
    {
        self.language_code = Some(value.into());
        self
    }
}

impl Method for GetBotShortDescription {
    type Response = BotShortDescription;

    fn into_payload(self) -> Result<Payload, PayloadError> {
        Payload::json("getMyShortDescription", self)
    }
}

/// Returns the current Telegram Stars balance of the bot.
#[derive(Clone, Copy, Debug)]
pub struct GetBotStarBalance;

impl Method for GetBotStarBalance {
    type Response = StarAmount;

    fn into_payload(self) -> Result<Payload, PayloadError> {
        Payload::empty("getMyStarBalance")
    }
}

/// Returns access settings of a managed bot.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct GetManagedBotAccessSettings {
    user_id: Integer,
}

impl From<Integer> for GetManagedBotAccessSettings {
    fn from(value: Integer) -> Self {
        Self { user_id: value }
    }
}

impl Method for GetManagedBotAccessSettings {
    type Response = BotAccessSettings;

    fn into_payload(self) -> Result<Payload, PayloadError> {
        Payload::json("getManagedBotAccessSettings", self)
    }
}

/// Returns the token of a managed bot.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct GetManagedBotToken {
    user_id: Integer,
}

impl From<Integer> for GetManagedBotToken {
    fn from(value: Integer) -> Self {
        Self { user_id: value }
    }
}

impl Method for GetManagedBotToken {
    type Response = String;

    fn into_payload(self) -> Result<Payload, PayloadError> {
        Payload::json("getManagedBotToken", self)
    }
}

/// Logs out from the Cloud Bot API.
///
/// You must log out a bot before running it locally,
/// otherwise there is no guarantee that the bot will receive updates.
///
/// After a successful call, you can immediately log in on a local server,
/// but will not be able to log in back to the Cloud Bot API server for 10 minutes.
#[derive(Clone, Copy, Debug)]
pub struct LogOut;

impl Method for LogOut {
    type Response = bool;

    fn into_payload(self) -> Result<Payload, PayloadError> {
        Payload::empty("logOut")
    }
}

/// Revokes the current token of a managed bot and generates a new one.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct ReplaceManagedBotToken {
    user_id: Integer,
}

impl From<Integer> for ReplaceManagedBotToken {
    fn from(value: Integer) -> Self {
        Self { user_id: value }
    }
}

impl Method for ReplaceManagedBotToken {
    type Response = String;

    fn into_payload(self) -> Result<Payload, PayloadError> {
        Payload::json("replaceManagedBotToken", self)
    }
}

/// Changes a list of commands of a bot.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Serialize)]
pub struct SetBotCommands {
    commands: Vec<BotCommand>,
    language_code: Option<String>,
    scope: Option<BotCommandScope>,
}

impl SetBotCommands {
    /// Creates a new `SetBotCommands`.
    ///
    /// # Arguments
    ///
    /// * `commands` - Commands to set.
    pub fn new(commands: impl IntoIterator<Item = BotCommand>) -> Self {
        Self {
            commands: commands.into_iter().collect(),
            language_code: None,
            scope: None,
        }
    }

    /// Sets a new language code.
    ///
    /// # Arguments
    ///
    /// * `value` - Two-letter ISO 639-1 language code;
    ///   if empty, commands will be applied to all users from the given scope,
    ///   for whose language there are no dedicated commands.
    pub fn with_language_code<T>(mut self, value: T) -> Self
    where
        T: Into<String>,
    {
        self.language_code = Some(value.into());
        self
    }

    /// Sets a new scope.
    ///
    /// # Arguments
    ///
    /// * `value` - Scope of users for which the commands are relevant;
    ///   default - [`BotCommandScope::Default`].
    pub fn with_scope(mut self, value: BotCommandScope) -> Self {
        self.scope = Some(value);
        self
    }
}

impl Method for SetBotCommands {
    type Response = bool;

    fn into_payload(self) -> Result<Payload, PayloadError> {
        Payload::json("setMyCommands", self)
    }
}

/// Changes default administrator rights requested by a bot
/// when it's added as an administrator to groups or channels.
///
/// These rights will be suggested to users,
/// but they are free to modify the list before adding the bot.
#[serde_with::skip_serializing_none]
#[derive(Clone, Copy, Debug, Default, Serialize)]
pub struct SetBotDefaultAdministratorRights {
    for_channels: Option<bool>,
    rights: Option<ChatAdministratorRights>,
}

impl SetBotDefaultAdministratorRights {
    /// Sets a new value of a `for_channels` flag.
    ///
    /// # Arguments
    ///
    /// * `value` - For channels - `true`; for groups and supergroups - `false`.
    pub fn with_for_channels(mut self, value: bool) -> Self {
        self.for_channels = Some(value);
        self
    }

    /// Sets new default administrator rights
    ///
    /// # Arguments
    ///
    /// * `value` - Default administrator rights;
    ///   if not specified, the default administrator rights will be cleared.
    pub fn with_rights(mut self, value: ChatAdministratorRights) -> Self {
        self.rights = Some(value);
        self
    }
}

impl Method for SetBotDefaultAdministratorRights {
    type Response = bool;

    fn into_payload(self) -> Result<Payload, PayloadError> {
        Payload::json("setMyDefaultAdministratorRights", self)
    }
}

/// Changes the description of a bot, which is shown in a chat with the bot if the chat is empty.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Default, Serialize)]
pub struct SetBotDescription {
    description: Option<String>,
    language_code: Option<String>,
}

impl SetBotDescription {
    /// Sets a new description.
    ///
    /// # Arguments
    ///
    /// * `value` - Description of the bot; 0-512 characters;
    ///   pass an empty string to remove the dedicated description
    ///   of the given language.
    pub fn with_description<T>(mut self, value: T) -> Self
    where
        T: Into<String>,
    {
        self.description = Some(value.into());
        self
    }

    /// Sets a new language code.
    ///
    /// # Arguments
    ///
    /// * `value` - Two-letter ISO 639-1 language code;
    ///   if empty, the description will be applied to all users
    ///   for whose language there is no dedicated description.
    pub fn with_language_code<T>(mut self, value: T) -> Self
    where
        T: Into<String>,
    {
        self.language_code = Some(value.into());
        self
    }
}

impl Method for SetBotDescription {
    type Response = bool;

    fn into_payload(self) -> Result<Payload, PayloadError> {
        Payload::json("setMyDescription", self)
    }
}

/// Changes the name of a bot.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Default, Serialize)]
pub struct SetBotName {
    language_code: Option<String>,
    name: Option<String>,
}

impl SetBotName {
    /// Sets a new language code.
    ///
    /// # Arguments
    ///
    /// * `value` - Two-letter ISO 639-1 language code;
    ///   if empty, the name will be shown to all users
    ///   for whose language there is no dedicated name.
    pub fn with_language_code<T>(mut self, value: T) -> Self
    where
        T: Into<String>,
    {
        self.language_code = Some(value.into());
        self
    }

    /// Sets a new name of a bot.
    ///
    /// # Arguments
    ///
    /// * `value` - New name of the bot; 0-64 characters;
    ///   pass an empty string to remove the dedicated name
    ///   of the given language.
    pub fn with_name<T>(mut self, value: T) -> Self
    where
        T: Into<String>,
    {
        self.name = Some(value.into());
        self
    }
}

impl Method for SetBotName {
    type Response = bool;

    fn into_payload(self) -> Result<Payload, PayloadError> {
        Payload::json("setMyName", self)
    }
}

/// Changes the profile photo of the bot.
#[derive(Debug)]
pub struct SetBotProfilePhoto {
    photo: InputProfilePhoto,
    parameters: SetBotProfilePhotoParameters,
}

impl SetBotProfilePhoto {
    /// Creates a new `SetBotProfilePhoto`.
    ///
    /// # Arguments
    ///
    /// * `photo` - The new profile photo to set
    pub fn new<T>(photo: T) -> Self
    where
        T: Into<InputProfilePhoto>,
    {
        Self {
            photo: photo.into(),
            parameters: Default::default(),
        }
    }
}

impl Method for SetBotProfilePhoto {
    type Response = bool;

    fn into_payload(self) -> Result<Payload, PayloadError> {
        let Self { photo, mut parameters } = self;
        let mut form = Form::default();
        parameters.photo = Some(photo.write(&mut form));
        parameters.serialize(&mut form)?;
        Payload::form("setMyProfilePhoto", form)
    }
}

#[serde_with::skip_serializing_none]
#[derive(Debug, Default, Serialize)]
struct SetBotProfilePhotoParameters {
    photo: Option<InputProfilePhotoData>,
}

/// Changes the settings of the bot.
///
/// Settings that aren't specified remain unchanged.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Default, Serialize)]
pub struct SetBotSettings {
    allows_users_to_create_topics: Option<bool>,
    callback_query_mode: Option<CallbackQueryMode>,
    can_communicate_with_bots: Option<bool>,
    can_connect_to_business: Option<bool>,
    can_join_groups: Option<bool>,
    can_manage_bots: Option<bool>,
    can_read_all_group_messages: Option<bool>,
    has_topic_sidebar: Option<bool>,
    has_topics_enabled: Option<bool>,
    inline_feedback_share_denominator: Option<Integer>,
    inline_query_placeholder: Option<String>,
    needs_inline_query_location: Option<bool>,
    supports_guest_queries: Option<bool>,
    supports_inline_queries: Option<bool>,
    supports_join_request_queries: Option<bool>,
}

impl SetBotSettings {
    /// Sets a new value for the `allows_users_to_create_topics` flag.
    ///
    /// # Arguments
    ///
    /// * `value` - Whether to allow users to
    ///   create and delete topics in private chats with the bot.
    pub fn with_allows_users_to_create_topics(mut self, value: bool) -> Self {
        self.allows_users_to_create_topics = Some(value);
        self
    }

    /// Sets a new callback query mode.
    ///
    /// # Arguments
    ///
    /// * `value` - Mode in which the bot receives callback queries
    ///   from buttons in messages sent by the bot.
    pub fn with_callback_query_mode(mut self, value: CallbackQueryMode) -> Self {
        self.callback_query_mode = Some(value);
        self
    }

    /// Sets a new value for the `can_communicate_with_bots` flag.
    ///
    /// # Arguments
    ///
    /// * `value` - Whether to allow the bot to communicate
    ///   with other bots in groups, private chats,
    ///   and through business accounts.
    pub fn with_can_communicate_with_bots(mut self, value: bool) -> Self {
        self.can_communicate_with_bots = Some(value);
        self
    }

    /// Sets a new value for the `can_connect_to_business` flag.
    ///
    /// # Arguments
    ///
    /// * `value` - Whether to allow connecting the bot to user accounts to manage them.
    pub fn with_can_connect_to_business(mut self, value: bool) -> Self {
        self.can_connect_to_business = Some(value);
        self
    }

    /// Sets a new value for the `can_join_groups` flag.
    ///
    /// # Arguments
    ///
    /// * `value` - Whether to allow adding the bot to groups.
    pub fn with_can_join_groups(mut self, value: bool) -> Self {
        self.can_join_groups = Some(value);
        self
    }

    /// Sets a new value for the `can_manage_bots` flag.
    ///
    /// # Arguments
    ///
    /// * `value` - Whether to allow creating other bots that will be controlled by the bot.
    pub fn with_can_manage_bots(mut self, value: bool) -> Self {
        self.can_manage_bots = Some(value);
        self
    }

    /// Sets a new value for the `can_read_all_group_messages` flag.
    ///
    /// # Arguments
    ///
    /// * `value` - Whether to disable privacy mode for the bot.
    pub fn with_can_read_all_group_messages(mut self, value: bool) -> Self {
        self.can_read_all_group_messages = Some(value);
        self
    }

    /// Sets a new value for the `has_topic_sidebar` flag.
    ///
    /// # Arguments
    ///
    /// * `value` - Whether to show topics in private chats with the bot in a sidebar.
    pub fn with_has_topic_sidebar(mut self, value: bool) -> Self {
        self.has_topic_sidebar = Some(value);
        self
    }

    /// Sets a new value for the `has_topics_enabled` flag.
    ///
    /// # Arguments
    ///
    /// * `value` - Whether to enable forum topic mode in private chats with the bot.
    pub fn with_has_topics_enabled(mut self, value: bool) -> Self {
        self.has_topics_enabled = Some(value);
        self
    }

    /// Sets a new inline feedback share denominator.
    ///
    /// # Arguments
    ///
    /// * `value` - Denominator of the share of chosen inline results
    ///   received by the bot.
    ///
    /// The bot receives 1 out of `inline_feedback_share_denominator` chosen results.
    ///
    /// Must be one of 1, 10, 100, or 1000.
    ///
    /// Pass 0 to stop receiving chosen inline results.
    pub fn with_inline_feedback_share_denominator(mut self, value: Integer) -> Self {
        self.inline_feedback_share_denominator = Some(value);
        self
    }

    /// Sets a new inline query placeholder.
    ///
    /// # Arguments
    ///
    /// * `value` - New placeholder for inline queries,
    ///   which is shown in the input field after the bot's username.
    ///
    /// Pass an empty string to use the default placeholder.
    pub fn with_inline_query_placeholder<T>(mut self, value: T) -> Self
    where
        T: Into<String>,
    {
        self.inline_query_placeholder = Some(value.into());
        self
    }

    /// Sets a new value for the `needs_inline_query_location` flag.
    ///
    /// # Arguments
    ///
    /// * `value` - Whether to request the location of the user with every
    ///   inline query to the bot.
    pub fn with_needs_inline_query_location(mut self, value: bool) -> Self {
        self.needs_inline_query_location = Some(value);
        self
    }

    /// Sets a new value for the `supports_guest_queries` flag.
    ///
    /// # Arguments
    ///
    /// * `value` - Whether to allow guest queries to the bot from chats it isn't a member of.
    pub fn with_supports_guest_queries(mut self, value: bool) -> Self {
        self.supports_guest_queries = Some(value);
        self
    }

    /// Sets a new value for the `supports_inline_queries` flag.
    ///
    /// # Arguments
    ///
    /// * `value` - Whether to enable inline mode for the bot.
    pub fn with_supports_inline_queries(mut self, value: bool) -> Self {
        self.supports_inline_queries = Some(value);
        self
    }

    /// Sets a new value for the `supports_join_request_queries` flag.
    ///
    /// # Arguments
    ///
    /// * `value` - Whether to allow assigning the bot to process join request queries.
    pub fn with_supports_join_request_queries(mut self, value: bool) -> Self {
        self.supports_join_request_queries = Some(value);
        self
    }
}

impl Method for SetBotSettings {
    type Response = bool;

    fn into_payload(self) -> Result<Payload, PayloadError> {
        Payload::json("setMySettings", self)
    }
}

/// Changes the short description of a bot, which is shown on the bot profile page
/// and is sent together with the link when users share the bot.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Default, Serialize)]
pub struct SetBotShortDescription {
    language_code: Option<String>,
    short_description: Option<String>,
}

impl SetBotShortDescription {
    /// Sets a new language code.
    ///
    /// # Arguments
    ///
    /// * `value` - Two-letter ISO 639-1 language code;
    ///   if empty, the short description will be applied
    ///   to all users for whose language there is no dedicated short description.
    pub fn with_language_code<T>(mut self, value: T) -> Self
    where
        T: Into<String>,
    {
        self.language_code = Some(value.into());
        self
    }

    /// Sets a new short description.
    ///
    /// # Arguments
    ///
    /// * `value` - Short description of a bot; 0-120 characters;
    ///   pass an empty string to remove the dedicated short description
    ///   of the given language.
    pub fn with_short_description<T>(mut self, value: T) -> Self
    where
        T: Into<String>,
    {
        self.short_description = Some(value.into());
        self
    }
}

impl Method for SetBotShortDescription {
    type Response = bool;

    fn into_payload(self) -> Result<Payload, PayloadError> {
        Payload::json("setMyShortDescription", self)
    }
}

/// Changes the access settings of a managed bot.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Serialize)]
pub struct SetManagedBotAccessSettings {
    user_id: Integer,
    is_access_restricted: bool,
    added_user_ids: Option<Vec<Integer>>,
}

impl SetManagedBotAccessSettings {
    /// Creates a new `SetManagedBotAccessSettings`.
    ///
    /// # Arguments
    ///
    /// * `user_id` - User identifier of the managed bot whose access settings will ne changed.
    /// * `is_access_restricted` - Whether only selected users can access the bot;
    ///   the bot's owner can always access it.
    pub fn new(user_id: Integer, is_access_restricted: bool) -> Self {
        Self {
            user_id,
            is_access_restricted,
            added_user_ids: None,
        }
    }

    /// Sets a new list of added user IDs.
    ///
    /// # Arguments
    ///
    /// * `value` - A list of up to 10 identifiers of users who will have access to the bot in addition to its owner.
    ///
    /// Ignored if `is_access_restricted` is false.
    pub fn with_added_user_ids<T>(mut self, value: T) -> Self
    where
        T: IntoIterator<Item = Integer>,
    {
        self.added_user_ids = Some(value.into_iter().collect());
        self
    }
}

impl Method for SetManagedBotAccessSettings {
    type Response = bool;

    fn into_payload(self) -> Result<Payload, PayloadError> {
        Payload::json("setManagedBotAccessSettings", self)
    }
}

/// Removes the profile photo of the bot.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct RemoveBotProfilePhoto;

impl Method for RemoveBotProfilePhoto {
    type Response = bool;

    fn into_payload(self) -> Result<Payload, PayloadError> {
        Payload::empty("removeMyProfilePhoto")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bot_command() {
        let err = BotCommand::new("", "description").unwrap_err().to_string();
        assert_eq!(err, "command name can have a length of 1 up to 32 characters, got 0");
        let err = BotCommand::new("2".repeat(33), "description").unwrap_err().to_string();
        assert_eq!(err, "command name can have a length of 1 up to 32 characters, got 33");
        let err = BotCommand::new("name", "d").unwrap_err().to_string();
        assert_eq!(
            err,
            "command description can have a length of 3 up to 256 characters, got 1"
        );
        let err = BotCommand::new("name", "d".repeat(257)).unwrap_err().to_string();
        assert_eq!(
            err,
            "command description can have a length of 3 up to 256 characters, got 257"
        );

        let bot_command = BotCommand::new("name", "description").unwrap();
        assert_eq!(bot_command.name(), "name");
        assert_eq!(bot_command.description(), "description");

        let bot_command = bot_command
            .with_name("test-override-name")
            .with_description("test-override-description")
            .with_is_ephemeral(true);
        assert_eq!(bot_command.name(), "test-override-name");
        assert_eq!(bot_command.description(), "test-override-description");
        assert!(bot_command.is_ephemeral().unwrap());
    }
}
