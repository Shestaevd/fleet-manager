//! Wire protocols of Fleet. The two links use separate message type maps:
//! - `agent_receiver`: between an agent and the receiver
//! - `client_receiver`: between an operator client and the receiver
pub mod agent_receiver;
pub mod client_receiver;
pub mod protocol;

#[cfg(test)]
mod test;
mod domain;

pub use domain::error::{ParseError, ProtocolError};
