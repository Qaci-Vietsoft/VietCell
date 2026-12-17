#![cfg(test)]
//! QA-AIH: the real HTTP provider against a local fake server on 127.0.0.1 -- no request ever
//! leaves the machine. Covers timeouts, unreachable providers, error statuses, malformed
//! bodies, and that the credential travels only in the header it belongs in.
//!
//! The live evaluation suite at the bottom is `#[ignore]`d and needs `VIETCELL_LIVE_AI_KEY`; it
//! is reported NOT RUN unless someone runs it deliberately with their own key.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};
use vietcell_assist::{
    config::Provider as Kind,
    http::HttpProvider,
    provider::{Error, Provider},
};

/// What the fake server does with the one connection it accepts.
#[derive(Clone)]
enum Behaviour {
    Respond {
        status: u16,
        body: String,
    },
    /// Accept, read the request, then never answer.
    Hang,
    /// Accept and close without a byte.
    Close,
}

/// Start a server for one connection; returns its URL and a receiver for the raw request.
fn serve(behaviour: Behaviour) -> (String, mpsc::Receiver<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let url = format!(
        "http://{}/v1/chat/completions",
        listener.local_addr().unwrap()
    );
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let Ok((mut stream, _)) = listener.accept() else {
            return;
        };
        let request = read_request(&mut stream);
        let _ = tx.send(request);
        match behaviour {
            Behaviour::Respond { status, body } => {
                let reply = format!(
                    "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(reply.as_bytes());
            }
            Behaviour::Hang => thread::sleep(Duration::from_secs(600)),
            Behaviour::Close => drop(stream),
        }
    });
    (url, rx)
}

fn read_request(stream: &mut TcpStream) -> String {
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let mut data = Vec::new();
    let mut buf = [0u8; 4096];
    loop {
        match stream.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => data.extend_from_slice(&buf[..n]),
        }
        let text = String::from_utf8_lossy(&data);
        if let Some(head_end) = text.find("\r\n\r\n") {
            let length = text[..head_end]
                .lines()
                .find_map(|l| {
                    l.to_ascii_lowercase()
                        .strip_prefix("content-length:")
                        .map(|v| v.trim().parse::<usize>().unwrap_or(0))
                })
                .unwrap_or(0);
            if data.len() >= head_end + 4 + length {
                break;
            }
        }
    }
    String::from_utf8_lossy(&data).into_owned()
}

fn openai_answer(text: &str) -> String {
    serde_json::json!({"choices": [{"message": {"role": "assistant", "content": text}}]})
        .to_string()
}

/// Run `complete` on a thread, giving up after `limit`: `None` means it was still blocked.
fn complete_within(provider: HttpProvider, limit: Duration) -> Option<Result<String, Error>> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(provider.complete("system", "tổng cột A"));
    });
    rx.recv_timeout(limit).ok()
}

const FAKE_KEY: &str = "sk-test-not-a-real-key-000";

/// QA-AIH-001: a well-formed answer comes back; the key is in the Authorization header only and
/// the description is in the body.
#[test]
fn qa_aih_successful_request_round_trips() {
    let (url, requests) = serve(Behaviour::Respond {
        status: 200,
        body: openai_answer("=SUM(A1:A10)"),
    });
    let provider = HttpProvider::new(Kind::OpenAiCompatible, url, "test-model", FAKE_KEY);
    let answer = complete_within(provider, Duration::from_secs(20)).expect("finished");
    assert_eq!(answer.expect("ok"), "=SUM(A1:A10)");
    let raw = requests
        .recv_timeout(Duration::from_secs(5))
        .expect("request seen");
    let (head, body) = raw.split_once("\r\n\r\n").expect("http request");
    assert!(head.contains(&format!("Bearer {FAKE_KEY}")));
    assert!(!body.contains(FAKE_KEY), "the key leaked into the body");
    assert!(
        body.contains("tổng cột A") || body.contains("t\\u1ed5ng"),
        "{body}"
    );
}

/// QA-AIH-002: a provider that accepts the connection and never answers must not hang the
/// request forever -- it fails within a bounded time. The default bound is checked to be
/// finite and modest; a short bound is then shown to actually fire against a silent server.
#[test]
fn qa_aih_a_provider_that_never_answers_times_out() {
    assert!(
        HttpProvider::new(Kind::OpenAiCompatible, "http://x", "m", FAKE_KEY).timeout()
            <= Duration::from_secs(120),
        "the default request bound must be finite and modest"
    );
    let (url, _requests) = serve(Behaviour::Hang);
    let provider = HttpProvider::new(Kind::OpenAiCompatible, url, "test-model", FAKE_KEY)
        .with_timeout(Duration::from_secs(3));
    let start = Instant::now();
    let result = complete_within(provider, Duration::from_secs(30));
    match result {
        None => panic!(
            "still blocked after {:?}: the HTTP provider has no timeout",
            start.elapsed()
        ),
        Some(Ok(text)) => panic!("a silent server produced an answer: {text}"),
        Some(Err(e)) => println!("QA-AIH-002: failed after {:?}: {e:?}", start.elapsed()),
    }
}

/// QA-AIH-003: nothing listening (offline / unreachable) is a request error, promptly.
#[test]
fn qa_aih_unreachable_provider_is_a_request_error() {
    let port = {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        l.local_addr().unwrap().port()
    };
    let provider = HttpProvider::new(
        Kind::OpenAiCompatible,
        format!("http://127.0.0.1:{port}/v1/chat/completions"),
        "m",
        FAKE_KEY,
    );
    let result = complete_within(provider, Duration::from_secs(40)).expect("finished");
    assert!(matches!(result, Err(Error::Request(_))), "{result:?}");
}

/// QA-AIH-004: error statuses are request errors that carry the status, and different
/// statuses read differently -- and never echo the key.
#[test]
fn qa_aih_error_statuses_are_reported_distinctly() {
    let mut messages = Vec::new();
    for (status, body) in [
        (401, r#"{"error":{"message":"Incorrect API key provided"}}"#),
        (
            429,
            r#"{"error":{"message":"You exceeded your current quota"}}"#,
        ),
        (500, r#"{"error":{"message":"server error"}}"#),
    ] {
        let (url, _r) = serve(Behaviour::Respond {
            status,
            body: body.into(),
        });
        let provider = HttpProvider::new(Kind::OpenAiCompatible, url, "m", FAKE_KEY);
        let result = complete_within(provider, Duration::from_secs(20)).expect("finished");
        let message = match result {
            Err(Error::Request(m)) => m,
            other => panic!("{status}: {other:?}"),
        };
        assert!(message.contains(&status.to_string()), "{status}: {message}");
        assert!(
            !message.contains(FAKE_KEY),
            "{status}: the key leaked: {message}"
        );
        messages.push(message);
    }
    messages.dedup();
    assert_eq!(messages.len(), 3);
}

/// QA-AIH-005: a body that is not the expected shape, or not JSON, or a connection closed
/// early, is an error -- never a panic, never an empty "answer".
#[test]
fn qa_aih_malformed_or_cut_responses_are_errors() {
    for behaviour in [
        Behaviour::Respond {
            status: 200,
            body: "not json".into(),
        },
        Behaviour::Respond {
            status: 200,
            body: r#"{"choices":[]}"#.into(),
        },
        Behaviour::Respond {
            status: 200,
            body: r#"{"choices":[{"message":{}}]}"#.into(),
        },
        Behaviour::Close,
    ] {
        let (url, _r) = serve(behaviour);
        let provider = HttpProvider::new(Kind::OpenAiCompatible, url, "m", FAKE_KEY);
        let result = complete_within(provider, Duration::from_secs(20)).expect("finished");
        assert!(result.is_err(), "{result:?}");
    }
}

/// QA-AIH-006: the Anthropic shape sends the key in its own header and parses its answer.
#[test]
fn qa_aih_anthropic_shape_round_trips() {
    let body =
        serde_json::json!({"content": [{"type": "text", "text": "=AVERAGE(B1:B5)"}]}).to_string();
    let (url, requests) = serve(Behaviour::Respond { status: 200, body });
    let provider = HttpProvider::new(Kind::Anthropic, url, "m", FAKE_KEY);
    let answer = complete_within(provider, Duration::from_secs(20)).expect("finished");
    assert_eq!(answer.expect("ok"), "=AVERAGE(B1:B5)");
    let raw = requests.recv_timeout(Duration::from_secs(5)).unwrap();
    assert!(
        raw.to_ascii_lowercase()
            .contains(&format!("x-api-key: {FAKE_KEY}"))
    );
}

/// QA-AIH-LIVE: live evaluation against a real provider. NOT part of the deterministic suite;
/// run deliberately with `VIETCELL_LIVE_AI_KEY=... cargo test -p vietcell-assist --test
/// qa_assist_http -- --ignored`. Reported as NOT RUN otherwise.
#[test]
#[ignore = "live AI evaluation: needs VIETCELL_LIVE_AI_KEY and network"]
fn qa_aih_live_evaluation() {
    let Ok(key) = std::env::var("VIETCELL_LIVE_AI_KEY") else {
        panic!("VIETCELL_LIVE_AI_KEY is not set");
    };
    let provider = HttpProvider::new(
        Kind::OpenAiCompatible,
        "https://api.openai.com/v1/chat/completions",
        "gpt-4o-mini",
        key,
    );
    let cases = [
        ("tổng các số từ A1 đến A10", "SUM"),
        ("trung bình cột B từ dòng 2 đến 20", "AVERAGE"),
        ("đếm số ô khác trống trong C1:C50", "COUNTA"),
    ];
    for (description, function) in cases {
        let context = vietcell_assist::draft::Context {
            description,
            vietnamese: true,
            functions: &[],
            names: &[],
        };
        let answer = vietcell_assist::draft::draft(&context, &provider).expect("answer");
        println!("LIVE {description:?} -> {answer}");
        assert!(
            answer.to_uppercase().contains(function),
            "{description}: {answer}"
        );
    }
}
