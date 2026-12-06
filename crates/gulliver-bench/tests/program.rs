//! The one program's ways in (DESIGN.md §8, rule 1): the same command gives the same answer from `call`, from `mcp`
//! and from the page's bridge under `serve`. The window uses that page and that bridge.

use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Command, Stdio};

const PROGRAM: &str = env!("CARGO_BIN_EXE_gulliver-bench");

fn demo() -> String {
    concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/corner-clinic").to_string()
}

fn call(arguments: &[&str]) -> (bool, String, String) {
    let out = Command::new(PROGRAM).arg("call").args(arguments).args(["--project", &demo(), "--as", "ann"]).output().unwrap();
    (out.status.success(), String::from_utf8_lossy(&out.stdout).to_string(), String::from_utf8_lossy(&out.stderr).to_string())
}

/// One request to the page's server, and what came back: the status line and the body.
fn http(port: u16, request: &str) -> (String, String) {
    let mut stream = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream.write_all(request.as_bytes()).unwrap();
    let mut said = String::new();
    stream.read_to_string(&mut said).unwrap();
    let (head, body) = said.split_once("\r\n\r\n").unwrap_or((&said, ""));
    (head.lines().next().unwrap_or_default().to_string(), body.to_string())
}

#[test]
fn one_command_answers_the_same_from_call_from_mcp_and_from_the_page() {
    let (ok, out, _) = call(&["contents", r#"{"target": "model:@corner-clinic"}"#]);
    assert!(ok);
    let called: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(called["count"], 25);

    // To an agent.
    let mut agent = Command::new(PROGRAM).args(["mcp", &demo(), "--as", "ann"]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let request = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": "contents", "arguments": { "target": "model:@corner-clinic" } } });
    writeln!(agent.stdin.take().unwrap(), "{request}").unwrap();
    let mut line = String::new();
    BufReader::new(agent.stdout.take().unwrap()).read_line(&mut line).unwrap();
    agent.wait().unwrap();
    let told: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(serde_json::from_str::<Value>(told["result"]["content"][0]["text"].as_str().unwrap()).unwrap(), called);

    // To the page, in a browser on this machine.
    let port = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap().local_addr().unwrap().port();
    let mut served = Command::new(PROGRAM).args(["serve", &demo(), "--as", "ann", "--port", &port.to_string()]).stderr(Stdio::null()).spawn().unwrap();
    for _ in 0..100 {
        if std::net::TcpStream::connect(("127.0.0.1", port)).is_ok() { break }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let body = r#"{"target": "model:@corner-clinic"}"#;
    let (status, said) = http(port, &format!("POST /call/contents HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Length: {}\r\n\r\n{body}", body.len()));
    let page = http(port, &format!("GET / HTTP/1.1\r\nHost: localhost:{port}\r\n\r\n"));
    let stranger = http(port, "GET / HTTP/1.1\r\nHost: bench.example.org\r\n\r\n");
    let outside = http(port, &format!("GET /../Cargo.toml HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n"));
    served.kill().unwrap();
    served.wait().unwrap();
    assert!(status.contains("200"), "{status}");
    assert_eq!(serde_json::from_str::<Value>(&said).unwrap()["ok"], called);
    assert!(page.0.contains("200") && page.1.contains("<title>Gulliver Bench</title>"), "{page:?}");
    assert!(stranger.0.contains("403"), "a caller that does not name this machine is refused: {stranger:?}");
    assert!(outside.0.contains("404"), "{outside:?}");
}

#[test]
fn a_wrong_call_fails_and_says_how() {
    let (ok, out, problem) = call(&["contents"]);
    assert!(!ok && out.is_empty() && problem.starts_with("contents needs `target`."), "{problem}");
    let (ok, _, problem) = call(&["contents", "model:@corner-clinic"]);
    assert!(!ok && problem.contains("the arguments are not JSON"), "{problem}");
    let named = Command::new(PROGRAM).args(["call", "project", "--project", &demo(), "--as", "../ann"]).output().unwrap();
    assert!(!named.status.success() && String::from_utf8_lossy(&named.stderr).contains("cannot be a person's name"));
}

#[test]
fn a_file_outside_the_project_is_named_by_the_way_there() {
    let (_, out, _) = call(&["library"]);
    let library: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(library["ids"][0]["files"][0], "../../../phase/schemas/core/control.schema.yaml");
    assert_eq!(library["ids"][1]["files"][0], "models/control.model.yaml");
}
