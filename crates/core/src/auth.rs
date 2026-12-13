//! Authentication domain: email validation, the login state machine, and the
//! session table.

use std::collections::HashMap;
use std::fmt;

use foldhash::fast::RandomState;

/// A user email address that has passed validation.
///
/// The wrapped address is personal data, so `Debug` is implemented manually to
/// redact its local part.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Email(String);

impl Email {
    /// Parses and validates an email address.
    ///
    /// The rule is deliberately loose for the first iteration: the input is
    /// trimmed and must be non-empty and contain an `@`.
    ///
    /// # Errors
    ///
    /// Returns [`AuthError::InvalidEmail`] if the input is empty after trimming
    /// or does not contain an `@`.
    pub fn parse(raw: &str) -> Result<Self, AuthError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() || !trimmed.contains('@') {
            return Err(AuthError::InvalidEmail);
        }

        Ok(Self(trimmed.to_string()))
    }

    /// Returns the validated address.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Email {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl fmt::Debug for Email {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Personal data: keep the domain for debugging, redact the local part.
        let domain = self.0.rsplit_once('@').map_or("", |(_, domain)| domain);
        write!(f, "Email(***@{domain})")
    }
}

/// Every error the authentication domain can produce.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthError {
    /// The submitted email is empty or does not contain `@`.
    InvalidEmail,
    /// The submitted one-time password does not match the pending one.
    InvalidOtp,
    /// The login flow is not in a state that allows the requested transition.
    UnexpectedState,
}

impl fmt::Display for AuthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidEmail => f.write_str("a non-empty email containing '@' is required"),
            Self::InvalidOtp => f.write_str("invalid one-time password"),
            Self::UnexpectedState => f.write_str("login flow is not in the expected state"),
        }
    }
}

impl std::error::Error for AuthError {}

/// Explicit state machine for the passwordless (email + one-time-password) login.
///
/// Placeholder: until OTP delivery exists, the shell auto-logs-in any valid
/// email by going straight from `LoggedOut` to `LoggedIn`. The `OtpPending`
/// state and its transitions pin down the intended interface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthFlow {
    LoggedOut,
    OtpPending { email: Email, otp: String },
    LoggedIn { email: Email },
}

impl AuthFlow {
    /// Begins a login from `LoggedOut`. The shell generates the one-time
    /// password (randomness is an effect) and passes it in; the core only
    /// records it.
    ///
    /// # Errors
    ///
    /// Returns [`AuthError::UnexpectedState`] if a login is already pending or
    /// the user is already logged in.
    pub fn request_login(&self, email: Email, otp: String) -> Result<Self, AuthError> {
        match self {
            Self::LoggedOut => Ok(Self::OtpPending { email, otp }),
            Self::OtpPending { .. } | Self::LoggedIn { .. } => Err(AuthError::UnexpectedState),
        }
    }

    /// Completes a pending login when `code` matches the issued one-time password.
    ///
    /// # Errors
    ///
    /// Returns [`AuthError::InvalidOtp`] if `code` does not match the pending
    /// one-time password, and [`AuthError::UnexpectedState`] if no login is
    /// pending.
    pub fn verify_otp(&self, code: &str) -> Result<Self, AuthError> {
        match self {
            Self::OtpPending { email, otp } if otp == code => Ok(Self::LoggedIn {
                email: email.clone(),
            }),
            Self::OtpPending { .. } => Err(AuthError::InvalidOtp),
            Self::LoggedOut | Self::LoggedIn { .. } => Err(AuthError::UnexpectedState),
        }
    }

    /// Auto-login used while OTP delivery does not exist yet.
    ///
    /// # Errors
    ///
    /// Returns [`AuthError::UnexpectedState`] if a login is already pending or
    /// the user is already logged in.
    pub fn login_without_otp(&self, email: Email) -> Result<Self, AuthError> {
        match self {
            Self::LoggedOut => Ok(Self::LoggedIn { email }),
            Self::OtpPending { .. } | Self::LoggedIn { .. } => Err(AuthError::UnexpectedState),
        }
    }

    /// Ends the current session.
    ///
    /// # Errors
    ///
    /// Returns [`AuthError::UnexpectedState`] if no session exists.
    pub fn logout(&self) -> Result<Self, AuthError> {
        match self {
            Self::LoggedIn { .. } => Ok(Self::LoggedOut),
            Self::LoggedOut | Self::OtpPending { .. } => Err(AuthError::UnexpectedState),
        }
    }
}

/// The session table: session tokens mapped to the authenticated email.
///
/// Tokens are generated by the shell (randomness is an effect) and handed to
/// the core together with the email. The table holds secrets and personal data,
/// so `Debug` renders its size only, never its contents.
#[derive(Default, Clone, PartialEq, Eq)]
pub struct Sessions {
    /// Sessions are looked up by exact token, never iterated, so the internal randomness in the foldhash hasher does not affect observable behavior.
    /// If iteration order becomes observable in the future, consider using [`FixedState`] instead of [`RandomState`].
    sessions: HashMap<String, Email, RandomState>,
}

impl Sessions {
    /// Creates an empty session table.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers `token` as a session for `email`.
    pub fn insert(&mut self, token: String, email: Email) {
        self.sessions.insert(token, email);
    }

    /// Returns the email belonging to `token`, if the session exists.
    #[must_use]
    pub fn get(&self, token: &str) -> Option<&Email> {
        self.sessions.get(token)
    }

    /// Removes the session for `token`, reporting whether it existed.
    pub fn remove(&mut self, token: &str) -> bool {
        self.sessions.remove(token).is_some()
    }
}

impl fmt::Debug for Sessions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Tokens are secrets and emails are personal data; never render them.
        f.debug_struct("Sessions")
            .field("sessions", &self.sessions.len())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn email(raw: &str) -> Email {
        Email::parse(raw).expect("test email should be valid")
    }

    #[test]
    fn parse_trims_and_accepts_plain_addresses() {
        let parsed = Email::parse("  settler@example.com  ").unwrap();
        assert_eq!(parsed.as_str(), "settler@example.com");
    }

    #[test]
    fn parse_rejects_empty_and_missing_at() {
        assert_eq!(Email::parse(""), Err(AuthError::InvalidEmail));
        assert_eq!(Email::parse("   "), Err(AuthError::InvalidEmail));
        assert_eq!(
            Email::parse("settler.example.com"),
            Err(AuthError::InvalidEmail)
        );
    }

    #[test]
    fn email_debug_redacts_the_local_part() {
        let rendered = format!("{:?}", email("settler@example.com"));

        assert!(rendered.contains("Email("));
        assert!(!rendered.contains("settler"));
    }

    #[test]
    fn sessions_debug_never_renders_contents() {
        let mut sessions = Sessions::new();
        sessions.insert(
            "super-secret-token".to_string(),
            email("settler@example.com"),
        );

        let rendered = format!("{sessions:?}");

        assert!(rendered.contains("sessions: 1"));
        assert!(!rendered.contains("super-secret-token"));
        assert!(!rendered.contains("settler"));
    }

    #[test]
    fn sessions_roundtrip() {
        let mut sessions = Sessions::new();
        assert!(sessions.get("token").is_none());

        sessions.insert("token".to_string(), email("settler@example.com"));
        assert_eq!(sessions.get("token"), Some(&email("settler@example.com")));

        assert!(sessions.remove("token"));
        assert!(!sessions.remove("token"));
        assert!(sessions.get("token").is_none());
    }

    #[test]
    fn otp_flow_requires_matching_code() {
        let flow = AuthFlow::LoggedOut
            .request_login(email("settler@example.com"), "123456".to_string())
            .unwrap();
        assert_eq!(flow.verify_otp("000000"), Err(AuthError::InvalidOtp));
        assert_eq!(
            flow.verify_otp("123456").unwrap(),
            AuthFlow::LoggedIn {
                email: email("settler@example.com")
            }
        );
    }

    #[test]
    fn otp_flow_rejects_wrong_state() {
        assert_eq!(
            AuthFlow::LoggedOut.verify_otp("123456"),
            Err(AuthError::UnexpectedState)
        );

        let logged_in = AuthFlow::LoggedOut
            .login_without_otp(email("settler@example.com"))
            .unwrap();
        assert_eq!(
            logged_in.verify_otp("123456"),
            Err(AuthError::UnexpectedState)
        );
    }

    #[test]
    fn login_cannot_start_twice() {
        let sender = email("settler@example.com");
        let flow = AuthFlow::LoggedOut
            .request_login(sender.clone(), "123456".to_string())
            .unwrap();

        assert_eq!(
            flow.request_login(sender.clone(), "654321".to_string()),
            Err(AuthError::UnexpectedState)
        );

        let logged_in = flow.verify_otp("123456").unwrap();
        assert_eq!(
            logged_in.request_login(sender, "654321".to_string()),
            Err(AuthError::UnexpectedState)
        );
    }

    #[test]
    fn logout_returns_to_logged_out() {
        let logged_in = AuthFlow::LoggedOut
            .login_without_otp(email("settler@example.com"))
            .unwrap();

        assert_eq!(logged_in.logout().unwrap(), AuthFlow::LoggedOut);
        assert_eq!(
            AuthFlow::LoggedOut.logout(),
            Err(AuthError::UnexpectedState)
        );
    }

    #[test]
    fn login_without_otp_requires_logged_out() {
        let sender = email("settler@example.com");
        let pending = AuthFlow::LoggedOut
            .request_login(sender.clone(), "123456".to_string())
            .unwrap();

        assert_eq!(
            pending.login_without_otp(sender.clone()),
            Err(AuthError::UnexpectedState)
        );

        let logged_in = AuthFlow::LoggedOut
            .login_without_otp(sender.clone())
            .unwrap();
        assert_eq!(
            logged_in.login_without_otp(sender),
            Err(AuthError::UnexpectedState)
        );
    }

    #[test]
    fn logout_requires_logged_in() {
        let pending = AuthFlow::LoggedOut
            .request_login(email("settler@example.com"), "123456".to_string())
            .unwrap();

        assert_eq!(pending.logout(), Err(AuthError::UnexpectedState));
    }
}
