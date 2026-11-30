use fleet_crypto::{Secret, TOKEN_HASH_BYTE_SIZE};

use crate::client_receiver::{AuthPasswordMessage, AuthTokenMessage, ClientReceiverPackage, MessageType};
use crate::domain::error::ProtocolError;
use crate::protocol::{Package, UnverifiedPackage};

const TOKEN: [u8; TOKEN_HASH_BYTE_SIZE] = [7u8; TOKEN_HASH_BYTE_SIZE];

fn body(packet: Vec<u8>) -> Vec<u8> {
    packet[4..].to_vec()
}

#[test]
fn auth_password_roundtrips_without_a_token_and_hides_the_password() {
    let message: AuthPasswordMessage = AuthPasswordMessage::new("alice".to_owned(), Secret { content: b"hunter2".to_vec() });
    let packet: Vec<u8> = message.encode().unwrap();

    assert_eq!(u32::from_be_bytes(packet[..4].try_into().unwrap()) as usize, packet.len() - 4);
    assert_eq!(packet[4], MessageType::AuthPassword.as_byte());
    assert_eq!(AuthPasswordMessage::decode(body(packet)).unwrap(), message);
    assert!(!format!("{message:?}").contains("hunter2"));
    assert_eq!(message.login(), "alice");
    assert_eq!(message.package_id(), message.package_id);
}

#[test]
fn auth_token_carries_the_session_token_in_the_header_and_the_login_in_the_payload() {
    let message: AuthTokenMessage = AuthTokenMessage::new("alice".to_owned());
    let packet: Vec<u8> = message.encode(&TOKEN).unwrap();

    assert_eq!(packet[4], MessageType::AuthToken.as_byte());
    assert_eq!(&packet[5..5 + TOKEN_HASH_BYTE_SIZE], TOKEN.as_slice());

    let (token, decoded): (Secret, AuthTokenMessage) = AuthTokenMessage::decode(body(packet)).unwrap();
    assert_eq!(token.content, TOKEN.to_vec());
    assert_eq!(decoded, message);
    assert_ne!(message.package_id, AuthTokenMessage::new("alice".to_owned()).package_id);
}

#[test]
fn a_session_token_of_the_wrong_size_and_a_message_of_another_type_are_rejected() {
    let message: AuthTokenMessage = AuthTokenMessage::new("alice".to_owned());
    for size in [0, TOKEN_HASH_BYTE_SIZE - 1, TOKEN_HASH_BYTE_SIZE + 1] {
        assert!(matches!(message.encode(&vec![1u8; size]), Err(ProtocolError::WrongTokenSize)));
    }

    let packet: Vec<u8> = AuthPasswordMessage::new("alice".to_owned(), Secret { content: vec![1] }).encode().unwrap();
    assert!(matches!(
        AuthTokenMessage::decode(body(packet)),
        Err(ProtocolError::UnexpectedMessageType { expected, actual })
            if expected == MessageType::AuthToken.as_byte() && actual == MessageType::AuthPassword.as_byte()
    ));
}

#[test]
fn every_client_message_type_byte_maps_back_to_itself() {
    for message_type in [MessageType::AuthPassword, MessageType::AuthToken] {
        assert_eq!(MessageType::try_from(message_type.as_byte()).unwrap(), message_type);
    }
    assert!(matches!(MessageType::try_from(0xB0), Err(ProtocolError::UnknownMessageType(0xB0))));
}
