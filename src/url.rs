//! Url and query parameters.
/// A URL wrapper splitting base and query.
#[derive(Debug, Clone, PartialEq)]
pub struct Url {
    /// Everything up to (not including) the `?`.
    base: String,
    /// Query parameters in order.
    parameters: Vec<Parameter>,
}

/// One `key=value` query parameter.
#[derive(Debug, Clone, PartialEq)]
pub struct Parameter {
    /// The key.
    pub key: String,
    /// The value.
    pub value: String,
}

impl Parameter {
    /// A key/value pair.
    pub fn new(key: &str, value: &str) -> Self {
        Self {
            key: key.to_string(),
            value: value.to_string(),
        }
    }

    /// The `key=value` wire form.
    pub fn encoded(&self) -> String {
        format!("{}={}", encode(&self.key), encode(&self.value))
    }
}

impl Url {
    /// A URL from a string; the query part, when present, becomes
    /// parameters.
    pub fn new(raw: &str) -> Self {
        match raw.split_once('?') {
            Some((base, query)) => Self {
                base: base.to_string(),
                parameters: query
                    .split('&')
                    .filter(|part| !part.is_empty())
                    .map(|pair| match pair.split_once('=') {
                        Some((key, value)) => Parameter::new(key, value),
                        None => Parameter::new(pair, ""),
                    })
                    .collect(),
            },
            None => Self {
                base: raw.to_string(),
                parameters: Vec::new(),
            },
        }
    }

    /// Sets the URL, replacing base and parameters.
    pub fn set_url(&mut self, raw: &str) {
        *self = Self::new(raw);
    }

    /// Appends a query parameter.
    pub fn add_parameter(&mut self, key: &str, value: &str) {
        self.parameters.push(Parameter::new(key, value));
    }

    /// Appends a query parameter, cpr-style builder form.
    pub fn set_parameter(&mut self, parameter: Parameter) {
        self.parameters.push(parameter);
    }

    /// Removes every parameter with the key.
    pub fn remove_parameter(&mut self, key: &str) {
        self.parameters.retain(|parameter| parameter.key != key);
    }

    /// The base without query.
    pub fn base(&self) -> &str {
        &self.base
    }

    /// The parameters, in order.
    pub fn parameters(&self) -> &[Parameter] {
        &self.parameters
    }

    /// The full wire form: `base?key=value&...`.
    pub fn encoded(&self) -> String {
        if self.parameters.is_empty() {
            return self.base.clone();
        }
        let query: Vec<String> = self.parameters.iter().map(Parameter::encoded).collect();
        format!("{}?{}", self.base, query.join("&"))
    }
}

impl From<&str> for Url {
    fn from(raw: &str) -> Self {
        Self::new(raw)
    }
}

/// Percent-encodes reserved characters, keeping unreserved ones.
/// Процент-кодирование; публичный алиас для body.
pub(crate) fn encode_public(text: &str) -> String {
    encode(text)
}

fn encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}
