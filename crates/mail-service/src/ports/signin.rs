//! An interactive sign-in a provider may offer (M12): the account's own
//! password first, then what the provider asks (a one-time code, a second
//! password, a captcha page), until it hands over the login its mail
//! servers take. Proton's goes through Bridge; IMAP has none.

use spectra_mail_core::Config;
use spectra_rt::BoxFuture;

/// What the sign-in needs next, or the login it ended with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// A one-time code (an authenticator app's).
    Code,
    /// A second password (Proton's mailbox password).
    SecondPassword,
    /// A captcha page to solve in a browser first.
    Captcha(String),
    Done(Login),
}

/// What the mail servers take once signed in.
#[derive(Clone, PartialEq, Eq)]
pub struct Login {
    pub username: String,
    pub password: String,
    /// Every address of the account (identities).
    pub addresses: Vec<String>,
    /// The certificate the servers present (PEM), when the provider
    /// hands it over (Bridge's own, kept in its vault).
    pub cert: Option<String>,
}

impl std::fmt::Debug for Login {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Login({} addresses)", self.addresses.len())
    }
}

/// An answer to `Code` or `SecondPassword`.
pub enum Answer {
    Code(String),
    SecondPassword(String),
}

/// Why it stopped, as error kinds the window words (`errorText`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignInError {
    /// Wrong address or password (`auth`).
    Refused,
    /// A wrong code (`code`): ask again.
    WrongCode,
    /// A wrong second password (`second_password`): ask again.
    WrongSecondPassword,
    /// The plan has no access for other apps (`free_plan`).
    FreePlan,
    /// Only a security key is set up (`security_key`).
    SecurityKeyOnly,
    /// No keychain to keep the login (`no_keychain`).
    NoKeychain,
    /// The provider's helper isn't there or doesn't answer (`no_bridge`),
    /// with words for the log.
    Unreachable(String),
    /// Another program holds the helper's control (`busy`).
    Busy,
    /// No sign-in running for this login (`not_started`).
    NotStarted,
    /// Anything else the provider said (`server`).
    Other(String),
}

impl SignInError {
    pub fn kind(&self) -> &'static str {
        match self {
            SignInError::Refused => "auth",
            SignInError::WrongCode => "code",
            SignInError::WrongSecondPassword => "second_password",
            SignInError::FreePlan => "free_plan",
            SignInError::SecurityKeyOnly => "security_key",
            SignInError::NoKeychain => "no_keychain",
            SignInError::Unreachable(_) => "no_bridge",
            SignInError::Busy => "busy",
            SignInError::NotStarted => "not_started",
            SignInError::Other(_) => "server",
        }
    }
}

pub type Result<T> = std::result::Result<T, SignInError>;

pub trait SignIn: Send + Sync {
    /// Starts with the account's address and its own password (passed on,
    /// never kept).
    fn start<'a>(
        &'a self,
        cfg: &'a Config,
        address: &'a str,
        password: String,
    ) -> BoxFuture<'a, Result<Step>>;

    fn answer<'a>(&'a self, address: &'a str, answer: Answer) -> BoxFuture<'a, Result<Step>>;

    /// Gives up a sign-in that waits for an answer.
    fn abort<'a>(&'a self, address: &'a str) -> BoxFuture<'a, ()>;
}
