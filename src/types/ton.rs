use serde::{Deserialize, Serialize};

use crate::types::{AreaPosition, UniqueGift};

/// Represents an NFT in the TON blockchain.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct TonNft {
    /// Address of the NFT.
    pub address: String,
    /// Index of the NFT
    /// among all NFTs from the collection
    /// as a decimal number.
    pub index: String,
    /// Name of the NFT.
    pub name: String,
    /// Description of the NFT.
    pub description: String,
    /// Attributes of the NFT.
    pub attributes: Option<Vec<TonNftAttribute>>,
    /// Address of the collection to which the NFT belongs;
    /// omitted if unknown.
    pub collection_address: Option<String>,
    /// The unique gift corresponding to the NFT.
    pub gift: Option<UniqueGift>,
}

/// Represents an attribute of an NFT in the TON blockchain.
#[derive(Clone, Debug, Deserialize, PartialEq, PartialOrd, Serialize)]
pub struct TonNftAttribute {
    /// Trait type of the attribute.
    pub trait_type: String,
    /// Value of the attribute.
    pub value: String,
}

/// Describes a TON wallet card,
/// which is shown on the profile page of a user to everyone.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct TonWalletCard {
    /// Wallet address.
    pub address: String,
    /// Balance of the wallet,
    /// in the smallest currency units of the cryptocurrency,
    /// as a decimal number.
    pub amount: String,
    /// Stickers placed on the card.
    pub stickers: Vec<TonWalletCardSticker>,
    /// Address of the NFT of one of the stickers,
    /// whose colors must be used for the background.
    ///
    /// Omitted if the default background must be used.
    pub background_nft_address: Option<String>,
}

/// Describes a sticker on a TON wallet card.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct TonWalletCardSticker {
    /// The NFT shown as the sticker.
    pub nft: TonNft,
    /// Position of the sticker on the card.
    pub position: AreaPosition,
}

/// Describes a service message about a transfer with a TON wallet.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct TonWalletTransfer {
    /// Unique identifier of the transaction;
    /// may be empty if the transfer hasn't been sent yet.
    pub transaction_id: String,
    /// Address of the transfer peer in the TON blockchain.
    pub peer_address: String,
    /// The amount of transferred cryptocurrency,
    /// in the smallest units of the cryptocurrency,
    /// as a decimal number;
    /// negative for outgoing transfers.
    pub amount: String,
    /// Comment added to the transfer;
    /// omitted if the comment is encrypted.
    pub comment: Option<String>,
}
