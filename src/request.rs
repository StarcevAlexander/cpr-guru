//! HTTP methods and authentication.
use std::fmt;

/// HTTP verbs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    /// GET.
    Get,
    /// POST.
    Post,
    /// PUT.
    Put,
    /// PATCH.
    Patch,
    /// DELETE.
    Delete,
    /// HEAD.
    Head,
}

impl Method {
    /// The wire token.
    pub fn token(&self) -> &'static str {
        match self {
            Method::Get => "GET",
            Method::Post => "POST",
            Method::Put => "PUT",
            Method::Patch => "PATCH",
            Method::Delete => "DELETE",
            Method::Head => "HEAD",
        }
    }
}

impl fmt::Display for Method {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.token())
    }
}

/// Basic auth credentials.
#[derive(Debug, Clone, PartialEq)]
pub struct Auth {
    /// The username.
    pub username: String,
    /// The password.
    pub password: String,
}

impl Auth {
    /// Credentials from username and password.
    pub fn basic(username: &str, password: &str) -> Self {
        Self {
            username: username.to_string(),
            password: password.to_string(),
        }
    }

    /// The `Authorization: Basic ...` header value (standard base64).
    pub fn header_value(&self) -> String {
        format!(
            "Basic {}",
            crate::response::base64_standard(
                format!("{}:{}", self.username, self.password).as_bytes()
            )
        )
    }
}
