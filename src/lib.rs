//! cpr-style HTTP client for Rust: a `Session` with Url/Header/Parameter/
//! Payload/Cookie/Multipart builders, `Get`/`Post`/`Put`/`Patch`/`Delete`
//! verbs, timeout, auth and redirects, served by a zero-dependency
//! HTTP/1.1 transport over std::net.
//!
//! ```no_run
//! use cpr_guru::{Payload, Session, Url};
//!
//! let mut session = Session::new();
//! session.set_url(Url::new("http://127.0.0.1:8080/echo"));
//! session.set_payload(Payload::form([("a", "1"), ("b", "2")]));
//! let response = session.post();
//! if response.error.is_some() {
//!     return;
//! }
//! assert!(response.status_code.is_success());
//! ```

pub mod body;
pub mod request;
pub mod response;
pub mod session;
pub mod url;

pub use body::Payload;
pub use request::{Auth, Method};
pub use response::{Response, StatusClass, StatusCode};
pub use session::Session;
pub use url::{Parameter, Url};
