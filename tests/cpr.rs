use cpr_guru::{Payload, Session, Url};

#[test]
fn url_encodes_and_manages_parameters() {
    let mut url = Url::new("http://host/path?a=1");
    assert_eq!(url.base(), "http://host/path");
    url.add_parameter("b", "text value");
    assert_eq!(url.encoded(), "http://host/path?a=1&b=text%20value");
    url.remove_parameter("a");
    assert_eq!(url.encoded(), "http://host/path?b=text%20value");
}

#[test]
fn form_payload_encodes_pairs() {
    let payload = Payload::form(vec![("key".to_string(), "value with space".to_string())]);
    assert_eq!(
        String::from_utf8(payload.encoded()).unwrap(),
        "key=value%20with%20space"
    );
    assert_eq!(payload.content_type(), "application/x-www-form-urlencoded");
}

#[test]
fn basic_auth_header_is_standard_base64() {
    use cpr_guru::Auth;
    let auth = Auth::basic("user", "pass");
    assert_eq!(auth.header_value(), "Basic dXNlcjpwYXNz");
}

#[test]
fn live_echo_round_trip_with_form_payload() {
    use std::io::{Read, Write};
    let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = server.local_addr().unwrap().port();

    let handle = std::thread::spawn(move || {
        let (mut stream, _) = server.accept().unwrap();
        let mut buffer = Vec::new();
        let mut chunk = [0u8; 1024];
        loop {
            let read = stream.read(&mut chunk).unwrap_or(0);
            if read == 0 {
                break;
            }
            buffer.extend_from_slice(&chunk[..read]);
            if buffer.windows(4).any(|w| w == b"\r\n\r\n") {
                break;
            }
        }
        let request = String::from_utf8_lossy(&buffer).to_string();
        let body = "ok=1&echo=true";
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            body
        );
        stream.write_all(response.as_bytes()).ok();
        request
    });

    let mut session = Session::new();
    session.set_url(Url::new(&format!("http://127.0.0.1:{port}/echo")));
    session.set_payload(Payload::form(vec![(
        "echo".to_string(),
        "true".to_string(),
    )]));
    session.set_timeout(2000);
    let response = session.post();

    let request = handle.join().unwrap();
    assert!(response.status_code.is_success());
    assert_eq!(response.text(), "ok=1&echo=true");
    assert!(request.starts_with("POST /echo HTTP/1.1"));
    assert!(request.contains("Content-Type: application/x-www-form-urlencoded"));
    assert!(request.contains("echo=true"));
}

#[test]
fn session_headers_and_payload_management() {
    let mut session = Session::new();
    session.set_header("X-Token", "abc");
    session.set_header("X-Token", "def");
    assert_eq!(session.headers().len(), 1, "replace-on-set keeps one");
    assert_eq!(session.headers()[0].1, "def");
    session.remove_header("x-token");
    assert!(session.headers().is_empty());
    session.set_payload(Payload::text("body"));
    session.clear_payload();
    assert!(!session.has_payload());
}

#[test]
fn connection_refused_returns_error_response_without_panicking() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    drop(listener);

    let mut session = Session::new();
    session.set_url(Url::new(&format!("http://127.0.0.1:{port}/gone")));
    session.set_timeout(500);
    let response = session.post();

    assert_eq!(response.status_code.0, 0);
    assert!(response.error.is_some());
    assert!(!response.status_code.is_success());
}
