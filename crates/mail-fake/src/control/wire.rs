//! The fake's side of Bridge's gRPC messages, declared again from Bridge's
//! public bridge.proto (not shared with the client: the fake checks the
//! client against the proto, not against itself).

use prost::{Message, Oneof};

#[derive(Clone, PartialEq, Message)]
pub struct Empty {}

#[derive(Clone, PartialEq, Message)]
pub struct StringValue {
    #[prost(string, tag = "1")]
    pub value: String,
}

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
pub struct User {
    #[prost(string, tag = "1")]
    pub id: String,
    #[prost(string, tag = "2")]
    pub username: String,
    #[prost(string, tag = "3")]
    pub avatar_text: String,
    #[prost(int32, tag = "4")]
    pub state: i32,
    #[prost(bool, tag = "5")]
    pub split_mode: bool,
    #[prost(int64, tag = "6")]
    pub used_bytes: i64,
    #[prost(int64, tag = "7")]
    pub total_bytes: i64,
    #[prost(bytes = "vec", tag = "8")]
    pub password: Vec<u8>,
    #[prost(string, repeated, tag = "9")]
    pub addresses: Vec<String>,
}

#[derive(Clone, PartialEq, Message)]
pub struct UserList {
    #[prost(message, repeated, tag = "1")]
    pub users: Vec<User>,
}

#[derive(Clone, PartialEq, Message)]
pub struct StreamEvent {
    #[prost(oneof = "Event", tags = "1, 2, 6")]
    pub event: Option<Event>,
}

#[derive(Clone, PartialEq, Oneof)]
pub enum Event {
    /// An app event (the client must skip what it doesn't read).
    #[prost(message, tag = "1")]
    App(Empty),
    #[prost(message, tag = "2")]
    Login(LoginEvent),
    #[prost(message, tag = "6")]
    Keychain(KeychainEvent),
}

#[derive(Clone, PartialEq, Message)]
pub struct LoginEvent {
    #[prost(oneof = "Login", tags = "1, 2, 3, 4, 5")]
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
}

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
pub struct KeychainEvent {
    #[prost(message, optional, tag = "2")]
    pub has_no_keychain: Option<Empty>,
}
