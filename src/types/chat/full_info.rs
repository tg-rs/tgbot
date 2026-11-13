use serde::{Deserialize, Serialize};

use crate::types::{
    AccentColor,
    AcceptedGiftTypes,
    Audio,
    Birthdate,
    BusinessIntro,
    BusinessLocation,
    BusinessOpeningHours,
    Chat,
    ChatLocation,
    ChatPermissions,
    ChatPhoto,
    ChatShareTheme,
    Community,
    Integer,
    Message,
    ProfileAccentColor,
    ReactionType,
    TonWalletCard,
    UniqueGiftColors,
    User,
    UserRating,
};

/// Type of the chat.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ChatFullInfoType {
    /// Channel chat.
    Channel,
    /// Group chat.
    Group,
    /// Private chat.
    Private,
    /// Supergroup chat.
    Supergroup,
}

/// Contains full information about a chat.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ChatFullInfo {
    /// Unique identifier for this chat.
    pub id: Integer,
    #[serde(rename = "type")]
    /// Type of the chat.
    pub chat_type: ChatFullInfoType,

    /// Identifier of the accent color for the chat name and backgrounds of the chat photo, reply header, and link preview.
    #[serde(rename = "accent_color_id")]
    pub accent_color: AccentColor,
    /// The maximum number of reactions that can be set on a message in the chat.
    pub max_reaction_count: Integer,

    /// List of available reactions allowed in the chat. If omitted, then all emoji reactions are allowed.
    pub available_reactions: Option<Vec<ReactionType>>,
    /// Custom emoji identifier of the emoji chosen by the chat for the reply header and link preview background.
    pub background_custom_emoji_id: Option<String>,
    /// Whether non-administrators can only get the list of bots and administrators in the chat.
    pub has_hidden_members: Option<bool>,
    /// Whether messages from the chat can't be forwarded to other chats.
    pub has_protected_content: Option<bool>,
    /// Whether new chat members will have access to old messages; available only to chat administrators.
    pub has_visible_history: Option<bool>,
    /// The time after which all messages sent to the chat will be automatically deleted; in seconds.
    pub message_auto_delete_time: Option<Integer>,
    /// Chat photo.
    pub photo: Option<ChatPhoto>,
    /// The most recent pinned message (by sending date).
    pub pinned_message: Option<Message>,
    /// Identifier of the accent color for the chat's profile background.
    #[serde(rename = "profile_accent_color_id")]
    pub profile_accent_color: Option<ProfileAccentColor>,
    /// Custom emoji identifier of the emoji chosen by the chat for its profile background.
    pub profile_background_custom_emoji_id: Option<String>,

    /// The list of all active chat usernames; for private chats, supergroups and channels.
    pub active_usernames: Option<Vec<String>>,
    /// For private chats, supergroups and channels,
    /// the theme of the screen for sharing a link to the user or the chat;
    /// omitted if the default theme is used.
    pub share_theme: Option<ChatShareTheme>,
    /// Username, for private chats, supergroups and channels.
    pub username: Option<String>,

    /// Description, for supergroups, channels and group chats.
    pub description: Option<String>,
    /// Primary invite link, for supergroups, channels and group chats.
    pub invite_link: Option<String>,

    /// Title, for supergroups, channels and group chats.
    pub title: Option<String>,

    /// Whether paid media messages can be sent or forwarded to the channel chat.
    ///
    /// The field is available only for channel chats.
    pub can_send_paid_media: Option<bool>,

    /// Unique identifier for the linked chat, i.e. the discussion group identifier for a channel and vice versa;
    /// for supergroups and channel chats.
    pub linked_chat_id: Option<Integer>,

    /// Bio of the other party in a private chat.
    pub bio: Option<String>,
    /// For private chats, the date of birth of the user.
    pub birthdate: Option<Birthdate>,
    /// For private chats with business accounts, the intro of the business.
    pub business_intro: Option<BusinessIntro>,
    /// For private chats with business accounts, the location of the business.
    pub business_location: Option<BusinessLocation>,
    /// For private chats with business accounts, the opening hours of the business.
    pub business_opening_hours: Option<BusinessOpeningHours>,
    /// Custom emoji identifier of the emoji status of the chat or the other party in a private chat.
    pub emoji_status_custom_emoji_id: Option<String>,
    /// Expiration date of the emoji status of the chat or the other party in a private chat, in Unix time, if any.
    pub emoji_status_expiration_date: Option<Integer>,
    /// First name of the other party in a private chat.
    pub first_name: Option<String>,
    /// The first audio added to the profile of the user.
    pub first_profile_audio: Option<Audio>,
    /// Whether privacy settings of the other party in the private chat
    /// allows to use `tg://user?id=<user_id>` links only in chats with the user.
    pub has_private_forwards: Option<bool>,
    /// Whether the privacy settings of the other party restrict
    /// sending voice and video note messages in the private chat.
    pub has_restricted_voice_and_video_messages: Option<bool>,
    /// Last name of the other party in a private chat.
    pub last_name: Option<String>,
    /// For private chats, the personal channel of the user.
    pub personal_chat: Option<Chat>,
    /// For private chats, the rating of the user if any
    pub rating: Option<UserRating>,
    /// For private chats, the TON wallet card of the user,
    /// which is shown on their profile page.
    pub ton_wallet_card: Option<TonWalletCard>,

    /// Whether the bot can change the group sticker set.
    pub can_set_sticker_set: Option<bool>,
    /// For supergroups, the name of the group's custom emoji sticker set.
    /// Custom emoji from this set can be used by all users and bots in the group.
    pub custom_emoji_sticker_set_name: Option<String>,
    /// Whether aggressive anti-spam checks are enabled in the supergroup.
    /// The field is only available to chat administrators.
    pub has_aggressive_anti_spam_enabled: Option<bool>,
    /// Whether the chat is the direct messages chat of a channel.
    pub is_direct_messages: Option<bool>,
    /// Whether the supergroup chat is a forum (has topics enabled).
    pub is_forum: Option<bool>,
    /// Whether users need to join the supergroup before they can send messages.
    pub join_to_send_messages: Option<bool>,
    /// Whether all users directly joining the supergroup need to be approved by supergroup administrators.
    pub join_by_request: Option<bool>,
    /// For supergroups, the location to which the supergroup is connected.
    pub location: Option<ChatLocation>,
    /// Information about the corresponding channel chat; for direct messages chats only.
    pub parent_chat: Option<Chat>,
    /// For supergroups, the minimum allowed delay between
    /// consecutive messages sent by each unprivileged user; in seconds.
    pub slow_mode_delay: Option<Integer>,
    /// For supergroups, name of the group sticker set.
    pub sticker_set_name: Option<String>,
    /// For supergroups, the minimum number of boosts that a non-administrator
    /// user needs to add in order to ignore slow mode and chat permissions.
    pub unrestrict_boost_count: Option<Integer>,

    /// Default chat member permissions, for groups and supergroups.
    pub permissions: Option<ChatPermissions>,

    /// Information about types of gifts that are accepted by the chat or by the corresponding user for private chats.
    pub accepted_gift_types: Option<AcceptedGiftTypes>,
    /// The number of Telegram Stars a general user have to pay to send a message to the chat.
    pub paid_message_star_count: Option<Integer>,
    /// The color scheme based on a unique gift
    /// that must be used for the chat's name,
    /// message replies and link previews.
    pub unique_gift_colors: Option<UniqueGiftColors>,

    /// The bot that processes join request queries in the chat.
    ///
    /// The field is only available to chat administrators.
    pub guard_bot: Option<User>,
    /// The community to which the chat belongs.
    pub community: Option<Community>,
}
