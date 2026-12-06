//! The window's page served to a browser on this machine: the same page and the same command table,
//! reached over HTTP in place of Tauri's bridge. It is for development and for tests. It listens on
//! the loopback address only and answers only a caller that names this machine as the host.
//! Standard library only, one request at a time.
//!
//! Serving people on a network, with sign-in, is the later phase (DESIGN.md §8) and is not this.

use bench_core::Bench;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;

/// Where the page's files are: as `tools/build-web.sh` built them.
fn web() -> PathBuf {
    std::env::var("GULLIVER_BENCH_WEB")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../web/dist")))
}

fn reply(stream: &mut TcpStream, status: &str, kind: &str, body: &[u8]) {
    let head = format!(
        "HTTP/1.1 {status}\r\n\
         Content-Type: {kind}\r\n\
         Content-Length: {}\r\n\
         Cache-Control: no-store\r\n\
         Connection: close\r\n\r\n",
        body.len()
    );
    let _ = stream
        .write_all(head.as_bytes())
        .and_then(|()| stream.write_all(body));
}

fn handle(mut stream: TcpStream, bench: &Bench, person: &str) -> Option<()> {
    let mut reader = BufReader::new(stream.try_clone().ok()?);
    let mut first = String::new();
    reader.read_line(&mut first).ok()?;
    let mut parts = first.split_whitespace();
    let (method, path) = (parts.next()?.to_string(), parts.next()?.to_string());
    let (mut length, mut local) = (0usize, false);
    loop {
        let mut line = String::new();
        reader.read_line(&mut line).ok()?;
        let line = line.trim_end();
        if line.is_empty() {
            break;
        }
        if let Some((name, said)) = line.split_once(':') {
            match name.to_ascii_lowercase().as_str() {
                "content-length" => length = said.trim().parse().unwrap_or(0),
                "host" => {
                    local = matches!(
                        said.trim().split(':').next(),
                        Some("127.0.0.1" | "localhost")
                    )
                }
                _ => {}
            }
        }
    }
    if !local {
        reply(
            &mut stream,
            "403 Forbidden",
            "text/plain",
            b"this answers only to this machine",
        );
        return Some(());
    }
    if let (true, Some(name)) = (method == "POST", path.strip_prefix("/call/")) {
        let mut body = vec![0u8; length.min(4 << 20)];
        reader.read_exact(&mut body).ok()?;
        let arguments: Value = if body.iter().all(u8::is_ascii_whitespace) {
            Value::Null
        } else {
            serde_json::from_slice(&body).unwrap_or(json!("not JSON"))
        };
        let answer = match bench.call(person, name, &arguments) {
            Ok(value) => json!({ "ok": value }),
            Err(problem) => json!({ "error": problem }),
        };
        reply(
            &mut stream,
            "200 OK",
            "application/json",
            answer.to_string().as_bytes(),
        );
        return Some(());
    }
    let wanted = path
        .split('?')
        .next()
        .unwrap_or("/")
        .trim_start_matches('/');
    let wanted = if wanted.is_empty() {
        "index.html"
    } else {
        wanted
    };
    if method != "GET"
        || wanted
            .split('/')
            .any(|part| part == ".." || part.is_empty())
    {
        reply(
            &mut stream,
            "404 Not Found",
            "text/plain",
            b"there is nothing at this address",
        );
        return Some(());
    }
    let kind = match wanted.rsplit('.').next() {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript",
        Some("css") => "text/css",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        _ => "application/octet-stream",
    };
    match std::fs::read(web().join(wanted)) {
        Ok(body) => reply(&mut stream, "200 OK", kind, &body),
        Err(_) => reply(
            &mut stream,
            "404 Not Found",
            "text/plain",
            format!("{wanted} is not among the page's files. Build them with tools/build-web.sh.")
                .as_bytes(),
        ),
    }
    Some(())
}

pub fn serve(bench: &Bench, person: &str, port: u16) -> Result<(), String> {
    if !web().join("index.html").is_file() {
        return Err(format!(
            "the page is not built: {} has no index.html. Run tools/build-web.sh.",
            web().display()
        ));
    }
    let listener = TcpListener::bind(("127.0.0.1", port))
        .map_err(|e| format!("cannot listen on port {port}: {e}"))?;
    eprintln!(
        "Gulliver Bench, for {person}, at http://127.0.0.1:{port}  (this machine only; stop with \
         Ctrl-C)"
    );
    for stream in listener.incoming().flatten() {
        let _ = handle(stream, bench, person);
    }
    Ok(())
}
