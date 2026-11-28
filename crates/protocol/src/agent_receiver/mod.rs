//! Protocol between an agent and the receiver.
//!
//! `Package` is used after registration, `UnverifiedPackage` for registration and for everything the receiver sends.
//! Every message an agent sends has a `mac_address` field; it is not part of the packet header.
pub mod agent_messages;
pub mod message_type;
pub mod receiver_messages;

pub use agent_messages::{
    AgentReceiverPackage, AwaitingProbationMessage, HeartBeatMessage, IntoHeartBeat, RegisteredMessage,
    RegistrationMessage,
};
pub use message_type::MessageType;
pub use receiver_messages::{
    ReceiverAgentPackage, RegistrationAcceptedMessage, RegistrationReceivedMessage, RegistrationVerifiedMessage,
};
