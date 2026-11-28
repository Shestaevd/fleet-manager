//! Protocol between an operator client and the receiver.
//!
//! `UnverifiedPackage` logs in with a password, `Package` with a session token.
pub mod client_messages;
pub mod message_type;
pub mod receiver_messages;

pub use client_messages::{AuthPasswordMessage, AuthTokenMessage, ClientReceiverPackage};
pub use message_type::MessageType;
pub use receiver_messages::ReceiverClientPackage;
