# cpr-guru

**cpr (C++ Requests) style HTTP client for Rust** — a `Session` with Url/Header/Parameter/Payload builders, `Get`/`Post`/`Put`/`Patch`/`Delete` verbs, Basic auth, timeout and redirect following, served by a zero-dependency HTTP/1.1 transport over `std::net`.

## Install

```toml
[dependencies]
cpr-guru = "0.1"
```

## Use

```rust,ignore
use cpr_guru::{Payload, Session, Url};

let mut session = Session::new();
session.set_url(Url::new("http://127.0.0.1:8080/echo"));
session.add_parameter("lang", "en");
session.set_payload(Payload::form(vec![("a".to_string(), "1".to_string())]));
session.set_timeout(2000);

let response = session.post();
assert!(response.status_code.is_success());
assert_eq!(response.text(), "ok");
```

## What is covered

- **Url**: base/query split, percent-encoded parameters, add/remove.
- **Session**: headers with replace-on-set, Basic auth (standard base64), timeout, redirect following with a hop limit and relative Location resolution.
- **Payload**: form-encoded pairs and raw bytes with explicit content type; Content-Length set automatically.
- **Response**: status code with classes, header lookup, text body, effective URL, elapsed milliseconds.
- **Transport**: zero-dependency HTTP/1.1 over `std::net` with `Connection: close`.
