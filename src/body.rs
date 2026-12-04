//! Request bodies: form-encoded, raw text and multipart.
/// A request payload.
#[derive(Debug, Clone, PartialEq)]
pub enum Payload {
    /// `application/x-www-form-urlencoded` key/value pairs.
    Form(Vec<(String, String)>),
    /// Raw body with an explicit content type.
    Raw {
        /// The body bytes.
        data: Vec<u8>,
        /// The Content-Type to send.
        content_type: String,
    },
}

impl Payload {
    /// Form payload from pairs of anything string-like.
    pub fn form(pairs: impl IntoIterator<Item = (impl Into<String>, impl Into<String>)>) -> Self {
        Payload::Form(
            pairs
                .into_iter()
                .map(|(key, value)| (key.into(), value.into()))
                .collect(),
        )
    }

    /// Raw text payload with `text/plain`.
    pub fn text(text: &str) -> Self {
        Payload::Raw {
            data: text.as_bytes().to_vec(),
            content_type: "text/plain".to_string(),
        }
    }

    /// Raw bytes payload with a content type.
    pub fn raw(data: &[u8], content_type: &str) -> Self {
        Payload::Raw {
            data: data.to_vec(),
            content_type: content_type.to_string(),
        }
    }

    /// The percent-encoded wire form of a form payload.
    pub fn encoded(&self) -> Vec<u8> {
        match self {
            Payload::Form(pairs) => {
                let encoded: Vec<String> = pairs
                    .iter()
                    .map(|(key, value)| {
                        format!(
                            "{}={}",
                            crate::url::encode_public(key),
                            crate::url::encode_public(value)
                        )
                    })
                    .collect();
                encoded.join("&").into_bytes()
            }
            Payload::Raw { data, .. } => data.clone(),
        }
    }

    /// The Content-Type this payload implies.
    pub fn content_type(&self) -> &str {
        match self {
            Payload::Form(_) => "application/x-www-form-urlencoded",
            Payload::Raw { content_type, .. } => content_type,
        }
    }
}
