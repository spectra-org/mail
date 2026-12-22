//! The messages of Bridge's gRPC this client uses, from Bridge's public
//! `internal/frontend/grpc/bridge.proto` (package `grpc`, service
//! `Bridge`), field numbers as there; fields we don't read are left out
//! (protobuf skips them).

use prost::{Message, Oneof};

#[derive(Clone, PartialEq, Message)]
pub struct Empty {}

#[derive(Clone, PartialEq, Message)]
pub struct StringValue {
    #[prost(string, tag = "1")]
    pub value: String,
}

/// `password` is base64 of the password (Bridge decodes it).
#[derive(Clone, PartialEq, Message)]
pub struct LoginRequest {
    #[prost(string, tag = "1")]
    pub username: String,
    #[prost(bytes = "vec", tag = "2")]
    pub password: Vec<u8>,
    #[prost(bool, optional, tag = "3")]
    pub use_hv_details: Option<bool>,
}

#[derive(Clone, PartialEq, Message)]
pub struct LoginAbortRequest {
    #[prost(string, tag = "1")]
    pub username: String,
}

#[derive(Clone, PartialEq, Message)]
pub struct EventStreamRequest {
    #[prost(string, tag = "1")]
    pub client_platform: String,
}

#[derive(Clone, PartialEq, Message)]
pub struct User {
    #[prost(string, tag = "1")]
    pub id: String,
    #[prost(string, tag = "2")]
    pub username: String,
    /// SIGNED_OUT 0, LOCKED 1, CONNECTED 2.
    #[prost(int32, tag = "4")]
    pub state: i32,
    #[prost(bool, tag = "5")]
    pub split_mode: bool,
    /// The Bridge password.
    #[prost(bytes = "vec", tag = "8")]
    pub password: Vec<u8>,
    #[prost(string, repeated, tag = "9")]
    pub addresses: Vec<String>,
}

pub const CONNECTED: i32 = 2;

#[derive(Clone, PartialEq, Message)]
pub struct UserList {
    #[prost(message, repeated, tag = "1")]
    pub users: Vec<User>,
}

#[derive(Clone, PartialEq, Message)]
pub struct StreamEvent {
    #[prost(oneof = "Event", tags = "2, 6")]
    pub event: Option<Event>,
}

#[derive(Clone, PartialEq, Oneof)]
pub enum Event {
    #[prost(message, tag = "2")]
    Login(LoginEvent),
    #[prost(message, tag = "6")]
    Keychain(KeychainEvent),
}

#[derive(Clone, PartialEq, Message)]
pub struct LoginEvent {
    #[prost(oneof = "Login", tags = "1, 2, 3, 4, 5, 6, 7, 8")]
    pub event: Option<Login>,
}

#[derive(Clone, PartialEq, Oneof)]
pub enum Login {
    #[prost(message, tag = "1")]
    Error(LoginError),
    #[prost(message, tag = "2")]
    TfaRequested(Username),
    #[prost(message, tag = "3")]
    TwoPasswordRequested(Username),
    #[prost(message, tag = "4")]
    Finished(Finished),
    #[prost(message, tag = "5")]
    AlreadyLoggedIn(Finished),
    #[prost(message, tag = "6")]
    HvRequested(Hv),
    #[prost(message, tag = "7")]
    FidoRequested(Username),
    #[prost(message, tag = "8")]
    TfaOrFidoRequested(Username),
}

/// LoginErrorType: USERNAME_PASSWORD_ERROR 0, FREE_USER 1,
/// CONNECTION_ERROR 2, TFA_ERROR 3, TFA_ABORT 4, TWO_PASSWORDS_ERROR 5,
/// TWO_PASSWORDS_ABORT 6, HV_ERROR 7, FIDO_* 8-10.
#[derive(Clone, PartialEq, Message)]
pub struct LoginError {
    #[prost(int32, tag = "1")]
    pub r#type: i32,
    #[prost(string, tag = "2")]
    pub message: String,
}

#[derive(Clone, PartialEq, Message)]
pub struct Username {
    #[prost(string, tag = "1")]
    pub username: String,
}

#[derive(Clone, PartialEq, Message)]
pub struct Finished {
    #[prost(string, tag = "1")]
    pub user_id: String,
    #[prost(bool, tag = "2")]
    pub was_signed_out: bool,
}

#[derive(Clone, PartialEq, Message)]
pub struct Hv {
    #[prost(string, tag = "1")]
    pub hv_url: String,
}

#[derive(Clone, PartialEq, Message)]
pub struct KeychainEvent {
    /// hasNoKeychain = 2 (an empty message); the others don't matter here.
    #[prost(message, optional, tag = "2")]
    pub has_no_keychain: Option<Empty>,
}
