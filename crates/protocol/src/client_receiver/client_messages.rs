use crate::client_receiver::MessageType;
use crate::protocol::{Package, UnverifiedPackage, postcard_message};
use fleet_crypto::Secret;
use fleet_model::RequestId;
use serde::{Deserialize, Serialize};

pub trait ClientReceiverPackage {
    fn login(&self) -> &str;
    fn package_id(&self) -> RequestId;
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AuthPasswordMessage {
    pub login: String,
    pub password: Secret,
    pub package_id: RequestId,
}

impl AuthPasswordMessage {
    pub fn new(login: String, password: Secret) -> Self {
        Self {
            login,
            password,
            package_id: RequestId::new(),
        }
    }
}

impl UnverifiedPackage for AuthPasswordMessage {
    const MESSAGE_TYPE: u8 = MessageType::AuthPassword.as_byte();
}

impl ClientReceiverPackage for AuthPasswordMessage {
    fn login(&self) -> &str {
        &self.login
    }

    fn package_id(&self) -> RequestId {
        self.package_id
    }
}

postcard_message!(AuthPasswordMessage);

/// The session token travels in the packet header, so the message has only the login.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AuthTokenMessage {
    pub login: String,
    pub package_id: RequestId,
}

impl AuthTokenMessage {
    pub fn new(login: String) -> Self {
        Self {
            login,
            package_id: RequestId::new(),
        }
    }
}

impl Package for AuthTokenMessage {
    const MESSAGE_TYPE: u8 = MessageType::AuthToken.as_byte();
}

impl ClientReceiverPackage for AuthTokenMessage {
    fn login(&self) -> &str {
        &self.login
    }

    fn package_id(&self) -> RequestId {
        self.package_id
    }
}

postcard_message!(AuthTokenMessage);
