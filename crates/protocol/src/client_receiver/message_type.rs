use crate::domain::error::ProtocolError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum MessageType {
    /// Client to receiver, no token: logs in with a login and a password. The receiver answers with a session token.
    AuthPassword = 0xA0,
    /// Client to receiver, with the session token in the header: logs in with a session token instead of a login
    /// and a password, for as long as the token is valid.
    AuthToken = 0xA1,
}

impl MessageType {
    pub const fn as_byte(self) -> u8 {
        self as u8
    }
}

impl From<MessageType> for u8 {
    fn from(message_type: MessageType) -> u8 {
        message_type.as_byte()
    }
}

impl TryFrom<u8> for MessageType {
    type Error = ProtocolError;

    fn try_from(byte: u8) -> Result<Self, Self::Error> {
        match byte {
            0xA0 => Ok(MessageType::AuthPassword),
            0xA1 => Ok(MessageType::AuthToken),
            other => Err(ProtocolError::UnknownMessageType(other)),
        }
    }
}
