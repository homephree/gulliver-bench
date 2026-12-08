//! The one program's ways in (DESIGN.md §8, rule 1): the same command gives the same answer from
//! `call`, from `mcp` and from the page's bridge under `serve`. The window uses that page and that
//! bridge.

use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};

const PROGRAM: &str = env!("CARGO_BIN_EXE_gulliver-bench");

fn demo() -> String {
    concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/corner-clinic").to_string()
}

fn call(arguments: &[&str]) -> (bool, String, String) {
    let out = Command::new(PROGRAM)
        .arg("call")
        .args(arguments)
        .args(["--project", &demo(), "--as", "ann"])
        .output()
        .unwrap();
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

/// The program serving the demo project to a browser. It is stopped when this is dropped.
struct Serving {
    program: Child,
    port: u16,
}

impl Serving {
    /// Starts `gulliver-bench serve` on a port nothing else has, and waits until it is listening.
    fn start() -> Serving {
        let free = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = free.local_addr().unwrap().port();
        drop(free);
        let program = Command::new(PROGRAM)
            .args(["serve", &demo(), "--as", "ann", "--port", &port.to_string()])
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let serving = Serving { program, port };
        for _ in 0..100 {
            if std::net::TcpStream::connect(("127.0.0.1", port)).is_ok() {
                return serving;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        panic!("the program did not begin to listen on port {port}");
    }

    /// Returns the address of a path on the server.
    fn url(&self, path: &str) -> String {
        format!("http://127.0.0.1:{}{path}", self.port)
    }
}

impl Drop for Serving {
    fn drop(&mut self) {
        let _ = self.program.kill();
        let _ = self.program.wait();
    }
}

#[test]
fn one_command_answers_the_same_from_call_from_mcp_and_from_the_page() {
    let (ok, out, _) = call(&["contents", r#"{"target": "model:@corner-clinic"}"#]);
    assert!(ok);
    let called: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(called["count"], 25);

    // To an agent.
    let mut agent = Command::new(PROGRAM)
        .args(["mcp", &demo(), "--as", "ann"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let request = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": { "name": "contents", "arguments": { "target": "model:@corner-clinic" } },
    });
    writeln!(agent.stdin.take().unwrap(), "{request}").unwrap();
    let mut line = String::new();
    BufReader::new(agent.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    agent.wait().unwrap();
    let told: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(told["result"]["content"][0]["text"].as_str().unwrap())
            .unwrap(),
        called
    );

    // To the page, in a browser on this machine.
    let serving = Serving::start();
    let served: Value = ureq::post(&serving.url("/call/contents"))
        .send_json(json!({ "target": "model:@corner-clinic" }))
        .unwrap()
        .body_mut()
        .read_json()
        .unwrap();
    assert_eq!(served, called);
    let page = ureq::get(&serving.url("/"))
        .call()
        .unwrap()
        .body_mut()
        .read_to_string()
        .unwrap();
    assert!(page.contains("<title>Gulliver Bench</title>"), "{page}");
}

#[test]
fn a_wrong_call_fails_and_says_how() {
    let (ok, out, problem) = call(&["contents"]);
    assert!(
        !ok && out.is_empty() && problem.starts_with("contents needs `target`."),
        "{problem}"
    );
    let (ok, out, problem) = call(&["nonsense"]);
    assert!(
        !ok && out.is_empty() && problem.starts_with("there is no command named nonsense."),
        "{problem}"
    );
    let (ok, _, problem) = call(&["contents", "model:@corner-clinic"]);
    assert!(
        !ok && problem.contains("the arguments are not JSON"),
        "{problem}"
    );
    let named = Command::new(PROGRAM)
        .args(["call", "project", "--project", &demo(), "--as", "../ann"])
        .output()
        .unwrap();
    assert!(
        !named.status.success()
            && String::from_utf8_lossy(&named.stderr).contains("cannot be a person's name")
    );
    let ported = Command::new(PROGRAM)
        .args(["serve", &demo(), "--port", "eighty"])
        .output()
        .unwrap();
    assert!(
        !ported.status.success()
            && String::from_utf8_lossy(&ported.stderr).contains("`eighty` is not one")
    );
}

#[test]
fn a_file_outside_the_project_is_named_by_the_way_there() {
    let (_, out, _) = call(&["library"]);
    let library: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(
        library["ids"][0]["files"][0],
        "../../../phase/schemas/core/control.schema.yaml"
    );
    assert_eq!(library["ids"][1]["files"][0], "models/control.model.yaml");
}

#[test]
fn render_writes_the_picture_that_view_answers_with() {
    let run = |arguments: &[&str]| {
        let out = Command::new(PROGRAM)
            .arg("render")
            .args(arguments)
            .args(["--project", &demo(), "--as", "ann"])
            .output()
            .unwrap();
        (
            out.status.success(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };
    // On standard output, the same SVG the command answers with.
    let (ok, printed, _) = run(&["model:@corner-clinic", "map"]);
    assert!(ok && printed.starts_with("<svg "));
    let (_, answered, _) = call(&[
        "view",
        r#"{"target": "model:@corner-clinic", "view": "map"}"#,
    ]);
    assert_eq!(
        serde_json::from_str::<Value>(&answered).unwrap()["svg"],
        printed
    );
    // Into a file, with what the view takes, the flags in any place.
    let file = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("around-service.svg");
    let _ = std::fs::remove_file(&file);
    let (ok, printed, _) = run(&[
        "--out",
        file.to_str().unwrap(),
        "schema:@phase",
        "around",
        r#"{"focus": "Service", "depth": 2}"#,
    ]);
    assert!(ok && printed.is_empty());
    let written = std::fs::read_to_string(&file).unwrap();
    assert!(
        written.starts_with("<svg ")
            && written.contains("data-element=\"https://humphries.tech/phase#Service\"")
    );
    // A grid has no picture, and a render with no target is told how.
    let (ok, _, problem) = run(&["model:@corner-clinic", "matrix"]);
    assert!(
        !ok && problem.contains("is a grid, not a picture"),
        "{problem}"
    );
    let (ok, _, problem) = run(&[]);
    assert!(
        !ok && problem.contains("render needs a target"),
        "{problem}"
    );
}
