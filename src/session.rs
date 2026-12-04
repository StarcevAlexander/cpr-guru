//! The cpr Session: builder methods plus the HTTP/1.1 transport.
use crate::body::Payload;
use crate::request::{Auth, Method};
use crate::response::Response;
use crate::url::Url;
use std::io::{Read, Write};
use std::net::TcpStream;

/// A reusable client: URL, headers, cookies, auth, timeout and redirects.
#[derive(Debug, Clone, Default)]
pub struct Session {
    url: Option<Url>,
    headers: Vec<(String, String)>,
    parameters: Vec<(String, String)>,
    payload: Option<Payload>,
    auth: Option<Auth>,
    timeout_ms: Option<u64>,
    max_redirects: usize,
    follow_redirects: bool,
}

impl Session {
    /// A fresh session with redirects followed up to 5 hops.
    pub fn new() -> Self {
        Self {
            max_redirects: 5,
            follow_redirects: true,
            ..Self::default()
        }
    }

    /// Sets the URL.
    pub fn set_url(&mut self, url: Url) -> &mut Self {
        self.url = Some(url);
        self
    }

    /// Adds a query parameter to the URL.
    pub fn add_parameter(&mut self, key: &str, value: &str) -> &mut Self {
        self.parameters.push((key.to_string(), value.to_string()));
        self
    }

    /// Sets a header, replacing earlier values of the same name.
    pub fn set_header(&mut self, name: &str, value: &str) -> &mut Self {
        self.headers
            .retain(|(existing, _)| !existing.eq_ignore_ascii_case(name));
        self.headers.push((name.to_string(), value.to_string()));
        self
    }

    /// Sets Basic auth.
    pub fn set_auth(&mut self, auth: Auth) -> &mut Self {
        self.auth = Some(auth);
        self
    }

    /// Sets the payload (form or raw).
    pub fn set_payload(&mut self, payload: Payload) -> &mut Self {
        self.payload = Some(payload);
        self
    }

    /// Sets the connect/read timeout in milliseconds.
    pub fn set_timeout(&mut self, milliseconds: u64) -> &mut Self {
        self.timeout_ms = Some(milliseconds);
        self
    }

    /// Enables or disables redirect following.
    pub fn set_follow_redirects(&mut self, follow: bool) -> &mut Self {
        self.follow_redirects = follow;
        self
    }

    /// Sets the redirect limit.
    pub fn set_max_redirects(&mut self, limit: usize) -> &mut Self {
        self.max_redirects = limit;
        self
    }

    /// GET.
    pub fn get(&self) -> Response {
        self.send(Method::Get)
    }

    /// POST with the payload.
    pub fn post(&self) -> Response {
        self.send(Method::Post)
    }

    /// PUT with the payload.
    pub fn put(&self) -> Response {
        self.send(Method::Put)
    }

    /// PATCH with the payload.
    pub fn patch(&self) -> Response {
        self.send(Method::Patch)
    }

    /// DELETE.
    pub fn delete(&self) -> Response {
        self.send(Method::Delete)
    }

    /// The request URL: session base + parameters + session parameters.
    /// Итоговый URL с параметрами сессии.
    pub fn effective_url(&self) -> String {
        let mut url = self.url.clone().unwrap_or_else(|| Url::new(""));
        for (key, value) in &self.parameters {
            url.add_parameter(key, value);
        }
        url.encoded()
    }

    fn build_request(&self, method: Method, url: &str) -> (Vec<u8>, Option<Payload>) {
        let payload = self.payload.clone();
        let mut request = format!(
            "{method} {} HTTP/1.1\r\nHost: {}\r\n",
            request_target(url),
            host_of(url)
        );
        let mut headers = self.headers.clone();
        if let Some(auth) = &self.auth {
            headers.push(("Authorization".to_string(), auth.header_value()));
        }
        if let Some(payload) = &payload {
            headers.push((
                "Content-Type".to_string(),
                payload.content_type().to_string(),
            ));
        }
        for (name, value) in headers {
            request.push_str(&format!("{name}: {value}\r\n"));
        }
        let body = payload.as_ref().map(Payload::encoded);
        if let Some(body) = &body {
            request.push_str(&format!("Content-Length: {}\r\n", body.len()));
        }
        request.push_str("Connection: close\r\n\r\n");
        let mut bytes = request.into_bytes();
        if let Some(body) = body {
            bytes.extend_from_slice(&body);
        }
        (bytes, self.payload.clone())
    }

    /// Sends one HTTP call with redirect following.
    pub fn send(&self, method: Method) -> Response {
        let started = std::time::Instant::now();
        let mut current_url = self.effective_url();
        let mut hops = 0usize;
        loop {
            let (request, _) = self.build_request(method, &current_url);
            let outcome = exchange(&current_url, &request, self.timeout_ms);
            let Ok((status, headers, body)) = outcome else {
                let elapsed = started.elapsed().as_millis() as u64;
                let message = outcome.unwrap_err().to_string();
                return Response {
                    status_code: crate::response::StatusCode(0),
                    headers: Vec::new(),
                    body: Vec::new(),
                    url: current_url,
                    elapsed_ms: elapsed,
                    error: Some(message),
                };
            };
            let code = crate::response::StatusCode(status);
            if self.follow_redirects
                && hops < self.max_redirects
                && matches!(code.class(), crate::response::StatusClass::Redirection)
                && let Some(location) = headers
                    .iter()
                    .find(|(name, _)| name.eq_ignore_ascii_case("location"))
                    .map(|(_, value)| value.clone())
            {
                current_url = resolve_relative(&current_url, &location);
                hops += 1;
                continue;
            }
            return Response {
                status_code: code,
                headers,
                body,
                url: current_url,
                elapsed_ms: started.elapsed().as_millis() as u64,
                error: None,
            };
        }
    }
}

fn host_of(url: &str) -> String {
    let authority = authority_of(url);
    match authority.rsplit_once(':') {
        Some((host, _)) => host.to_string(),
        None => authority,
    }
}

fn authority_of(url: &str) -> String {
    let without_scheme = url
        .strip_prefix("http://")
        .or_else(|| url.strip_prefix("https://"))
        .unwrap_or(url);
    without_scheme
        .split('/')
        .next()
        .unwrap_or(without_scheme)
        .to_string()
}

/// Относительный Location: `scheme://authority` + путь; абсолютный — как есть.
fn resolve_relative(base: &str, location: &str) -> String {
    if location.starts_with("http://") || location.starts_with("https://") {
        return location.to_string();
    }
    let (base_no_query, _) = base.split_once('?').unwrap_or((base, ""));
    let scheme_end = base_no_query.find("//").map(|found| found + 2).unwrap_or(0);
    let authority_end = scheme_end
        + base_no_query[scheme_end..]
            .find('/')
            .unwrap_or(base_no_query.len() - scheme_end);
    let root = &base_no_query[..authority_end];
    if root.ends_with('/') || location.starts_with('/') {
        format!("{root}{location}")
    } else {
        format!("{root}/{location}")
    }
}

type ExchangeOutcome = std::io::Result<(u16, Vec<(String, String)>, Vec<u8>)>;

fn exchange(url: &str, request: &[u8], timeout_ms: Option<u64>) -> ExchangeOutcome {
    let address = host_of(url);
    let mut stream = TcpStream::connect((address.as_str(), port_of(url)))?;
    stream
        .set_read_timeout(Some(std::time::Duration::from_millis(
            timeout_ms.unwrap_or(5000),
        )))
        .ok();
    stream.write_all(request)?;
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw)?;

    let header_end = raw
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .map(|found| found + 4)
        .unwrap_or(raw.len());
    let head = String::from_utf8_lossy(&raw[..header_end.saturating_sub(4)]).to_string();
    let body = raw[header_end.min(raw.len())..].to_vec();
    let mut lines = head.lines();
    let status_line = lines.next().unwrap_or_default();
    let status = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|code| code.parse::<u16>().ok())
        .unwrap_or_default();
    let mut headers = Vec::new();
    for line in lines {
        if let Some((name, value)) = line.split_once(':') {
            headers.push((name.trim().to_string(), value.trim().to_string()));
        }
    }
    Ok((status, headers, body))
}

fn port_of(url: &str) -> u16 {
    let authority = authority_of(url);
    match authority.rsplit_once(':') {
        Some((_, port)) => port.parse().unwrap_or(80),
        None => {
            if url.starts_with("https://") {
                443
            } else {
                80
            }
        }
    }
}

/// Цель запроса: path + query (origin-form).
fn request_target(url: &str) -> String {
    let without_scheme = url
        .strip_prefix("http://")
        .or_else(|| url.strip_prefix("https://"))
        .unwrap_or(url);
    let slash = without_scheme.find('/').unwrap_or(without_scheme.len());
    let target = &without_scheme[slash..];
    if target.is_empty() {
        "/".to_string()
    } else {
        target.to_string()
    }
}

impl Session {
    /// Удаляет заголовок по имени.
    pub fn remove_header(&mut self, name: &str) -> &mut Self {
        self.headers
            .retain(|(existing, _)| !existing.eq_ignore_ascii_case(name));
        self
    }

    /// Сбрасывает payload.
    pub fn clear_payload(&mut self) -> &mut Self {
        self.payload = None;
        self
    }

    /// Есть ли активный payload.
    pub fn has_payload(&self) -> bool {
        self.payload.is_some()
    }

    /// Заголовки сессии.
    pub fn headers(&self) -> &[(String, String)] {
        &self.headers
    }
}
