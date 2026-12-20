//! The one program's ways in (DESIGN.md §8, rule 1): the same command gives the same answer from
//! `call`, from `mcp` and from the page's bridge under `serve`. The window uses that page and that
//! bridge.

use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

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
    /// What the program says, kept open so that it can go on saying it.
    _said: BufReader<std::process::ChildStderr>,
}

impl Serving {
    /// Starts `gulliver-bench serve` on whatever port the system gives it, and reads which from
    /// the line the program says once it is listening.
    fn start() -> Serving {
        let mut program = Command::new(PROGRAM)
            .args(["serve", &demo(), "--as", "ann", "--port", "0"])
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut said = BufReader::new(program.stderr.take().unwrap());
        let mut listening = String::new();
        said.read_line(&mut listening).unwrap();
        let after = listening.split("http://127.0.0.1:").nth(1);
        let port = after.and_then(|rest| rest.split_whitespace().next());
        let port = port.and_then(|port| port.parse().ok());
        Serving {
            program,
            port: port.unwrap_or_else(|| panic!("the program did not say its port: {listening}")),
            _said: said,
        }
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

/// The program serving the demo project's commands to an agent, with the agent's end held here.
struct Agent {
    program: Child,
    to: ChildStdin,
    from: BufReader<ChildStdout>,
    asked: u64,
    /// What the program told the agent when it connected.
    told: String,
}

impl Agent {
    /// Starts `gulliver-bench mcp` and greets it as an agent does.
    fn start() -> Agent {
        let mut program = Command::new(PROGRAM)
            .args(["mcp", &demo(), "--as", "ann"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let to = program.stdin.take().unwrap();
        let from = BufReader::new(program.stdout.take().unwrap());
        let mut agent = Agent {
            program,
            to,
            from,
            asked: 0,
            told: String::new(),
        };
        let me = json!({ "name": "the tests", "version": "0" });
        let hello =
            json!({ "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": me });
        let greeted = agent.ask("initialize", hello);
        assert_eq!(greeted["result"]["serverInfo"]["name"], "gulliver-bench");
        agent.told = greeted["result"]["instructions"]
            .as_str()
            .unwrap()
            .to_string();
        agent.say(json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }));
        agent
    }

    /// Sends one message.
    fn say(&mut self, message: Value) {
        writeln!(self.to, "{message}").unwrap();
    }

    /// Sends a request and waits for the answer to it.
    fn ask(&mut self, method: &str, params: Value) -> Value {
        self.asked += 1;
        let id = self.asked;
        self.say(json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }));
        loop {
            let mut line = String::new();
            let read = self.from.read_line(&mut line).unwrap();
            assert!(read > 0, "the program stopped before answering {method}");
            let answer: Value = serde_json::from_str(&line).unwrap();
            if answer["id"] == id {
                return answer;
            }
        }
    }

    /// Calls a tool, and returns whether it was refused and what it said.
    fn call(&mut self, name: &str, arguments: Value) -> (bool, String) {
        let answer = self.ask(
            "tools/call",
            json!({ "name": name, "arguments": arguments }),
        );
        let result = &answer["result"];
        let text = result["content"][0]["text"].as_str().unwrap_or_default();
        (result["isError"] == true, text.to_string())
    }
}

impl Drop for Agent {
    fn drop(&mut self) {
        let _ = self.program.kill();
        let _ = self.program.wait();
    }
}

#[test]
fn an_agent_is_offered_the_table_as_tools_whose_schemas_say_what_each_takes() {
    let mut agent = Agent::start();
    let listed = agent.ask("tools/list", json!({}));
    let tools = listed["result"]["tools"].as_array().unwrap();
    let (_, out, _) = call(&["commands"]);
    let commands: Value = serde_json::from_str(&out).unwrap();
    let names = |list: &[Value]| -> Vec<String> {
        let name = |item: &Value| item["name"].as_str().unwrap().to_string();
        list.iter().map(name).collect()
    };
    // Every command that stays within the open project, and none that reaches beyond it.
    let rows = commands.as_array().unwrap().iter();
    let within: Vec<Value> = rows
        .filter(|row| row["reach"] == "project")
        .cloned()
        .collect();
    assert_eq!(names(tools), names(&within));
    for beyond in ["open", "survey", "new-project", "reveal"] {
        assert!(!names(tools).contains(&beyond.to_string()), "{beyond}");
    }

    let view = tools.iter().find(|tool| tool["name"] == "view").unwrap();
    let takes = &view["inputSchema"];
    // `view` needs a target or a saved view, so neither is required alone; a command that needs
    // one thing says so.
    assert_eq!(takes["required"], json!([]));
    let thing = tools.iter().find(|tool| tool["name"] == "thing").unwrap();
    assert!(
        thing["inputSchema"]["required"]
            .to_string()
            .contains("target")
    );
    assert_eq!(takes["additionalProperties"], false);
    let properties = &takes["properties"];
    assert_eq!(properties["target"]["type"], "string");
    assert!(properties["names"]["type"].to_string().contains("boolean"));
    // What may be left unsaid says so: not said, the view chooses what is shut.
    assert_eq!(properties["shut"]["type"], json!(["array", "null"]));
    let layouts = properties["layout"].to_string();
    assert!(
        layouts.contains("\"mrtree\"") && layouts.contains("\"rectpacking\""),
        "a choice's schema names what can be chosen: {layouts}"
    );
    let said = properties["focus"]["description"].as_str().unwrap();
    assert!(said.starts_with("The thing the view starts from"), "{said}");

    // A call the bench refuses is an answer, in the bench's words, marked as an error.
    let (refused, why) = agent.call("contents", json!({}));
    assert!(refused && why.contains("missing field `target`"), "{why}");
    let (refused, why) = agent.call("nonsense", json!({}));
    assert!(
        refused && why.contains("no command named nonsense"),
        "{why}"
    );
    let (refused, why) = agent.call("view", json!({ "target": "model:@m", "layout": "up" }));
    assert!(refused && why.contains("unknown variant `up`"), "{why}");
    // What the bench does not offer is refused by the protocol.
    let unknown = agent.ask("resources/list", json!({}));
    assert_eq!(unknown["error"]["code"], -32601);
}

#[test]
fn an_agent_is_told_whom_it_acts_for_and_is_held_to_that_persons_changes() {
    let mut agent = Agent::start();
    // On connecting: whom it acts for, the limit, the skills, the library and the class names.
    let told = agent.told.clone();
    for said in [
        "You act for ann.",
        "`changes/ann/<variant>/`",
        "- working-in-a-variant: ",
        "- model:@corner-clinic, written in phase",
        "## Operations (4)",
        "Process, Service, Staff, System",
    ] {
        assert!(
            told.contains(said),
            "the briefing does not say {said:?}:\n{told}"
        );
    }

    // A command that reaches beyond the project is refused, though the bench has it.
    let answer = agent.ask(
        "tools/call",
        json!({ "name": "open", "arguments": { "project": demo() } }),
    );
    assert_eq!(answer["result"]["isError"], true);
    assert_eq!(answer["result"]["structuredContent"]["kind"], "not-allowed");
    // A write outside the person's changes is refused, and says where a write may go.
    let outside = json!({ "file": "models/operations.model.yaml", "text": "id: corner-clinic\n" });
    let answer = agent.ask(
        "tools/call",
        json!({ "name": "write-file", "arguments": outside }),
    );
    let result = &answer["result"];
    assert_eq!(result["isError"], true);
    assert_eq!(result["structuredContent"]["kind"], "not-allowed");
    let why = result["content"][0]["text"].as_str().unwrap();
    assert!(why.contains("changes/ann/<variant>/"), "{why}");
    // What it may read, it reads.
    let (refused, read) = agent.call(
        "read-file",
        json!({ "file": "models/operations.model.yaml" }),
    );
    assert!(!refused && read.contains("svc-day-surgery"), "{read}");
}

#[test]
fn one_command_answers_the_same_from_call_from_mcp_and_from_the_page() {
    let (ok, out, _) = call(&["contents", r#"{"target": "model:@corner-clinic"}"#]);
    assert!(ok);
    let called: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(called["count"], 25);

    // To an agent.
    let (refused, told) =
        Agent::start().call("contents", json!({ "target": "model:@corner-clinic" }));
    assert!(!refused, "{told}");
    assert_eq!(serde_json::from_str::<Value>(&told).unwrap(), called);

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
fn a_text_comes_in_parts_from_call_and_to_the_page_and_together_they_are_the_answer() {
    let ask = json!({ "target": "model:@corner-clinic" });
    let (_, whole, _) = call(&["view", &ask.to_string()]);
    let whole: Value = serde_json::from_str(&whole).unwrap();
    // Each line is a part: the beginning, a section at a time, the end.
    let gathered = |lines: &str| -> Value {
        let mut parts = lines
            .lines()
            .map(|line| serde_json::from_str::<Value>(line).unwrap());
        let begin = parts.next().unwrap();
        assert_eq!(begin["part"], "begin");
        let mut text = begin["answer"].clone();
        let sections: Vec<Value> = parts
            .by_ref()
            .take_while(|part| part["part"] == "section")
            .map(|part| part["section"].clone())
            .collect();
        assert!(parts.next().is_none(), "the end is the last part");
        text["sections"] = Value::Array(sections);
        text
    };
    let (ok, lines, _) = call(&["--parts", "view", &ask.to_string()]);
    assert!(ok && lines.ends_with("{\"part\":\"end\"}\n"), "{lines}");
    assert_eq!(gathered(&lines), whole);

    let serving = Serving::start();
    let mut served = ureq::post(&serving.url("/parts/view"))
        .send_json(&ask)
        .unwrap();
    let kind = served
        .headers()
        .get("content-type")
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();
    assert_eq!(kind, "application/x-ndjson");
    assert_eq!(
        gathered(&served.body_mut().read_to_string().unwrap()),
        whole
    );

    // A call that is refused is refused as it is whole: no part is sent.
    let nothing = json!({ "target": "model:@nothing" });
    let refused = ureq::post(&serving.url("/parts/view"))
        .config()
        .http_status_as_error(false)
        .build()
        .send_json(&nothing)
        .unwrap();
    assert_eq!(refused.status(), 404);
    let (ok, out, problem) = call(&["--parts", "view", &nothing.to_string()]);
    assert!(
        !ok && out.is_empty() && problem.contains("not-found"),
        "{problem}"
    );
}

#[test]
fn a_refusal_says_its_kind_to_call_and_to_an_agent() {
    let nobody = json!({ "target": "model:@corner-clinic", "id": "nobody" });
    let (ok, _, problem) = call(&["thing", &nobody.to_string()]);
    let called: Value = serde_json::from_str(&problem).expect(&problem);
    assert!(!ok);
    assert_eq!(called["kind"], "not-found");

    // An agent reads the sentence, and is given the same refusal as data.
    let mut agent = Agent::start();
    let answer = agent.ask(
        "tools/call",
        json!({ "name": "thing", "arguments": nobody }),
    );
    let result = &answer["result"];
    assert_eq!(result["isError"], true);
    assert_eq!(result["content"][0]["text"], called["error"]);
    assert_eq!(result["structuredContent"], called);
}

/// Runs the program with these words, and returns whether it succeeded and what it wrote to
/// standard error.
fn program(words: &[&str]) -> (bool, String) {
    let out = Command::new(PROGRAM).args(words).output().unwrap();
    let problem = String::from_utf8_lossy(&out.stderr).to_string();
    (out.status.success(), problem)
}

#[test]
fn a_wrong_call_fails_and_says_how() {
    // A call the bench refuses is JSON, as an answer is: its kind, and why in a sentence.
    let (ok, out, problem) = call(&["contents"]);
    assert!(!ok && out.is_empty(), "{out}");
    let refused: Value = serde_json::from_str(&problem).expect(&problem);
    assert_eq!(refused["kind"], "invalid");
    let why = refused["error"].as_str().unwrap();
    assert!(
        why.starts_with("contents cannot be called that way: missing field `target`."),
        "{why}"
    );
    let (ok, out, problem) = call(&["nonsense"]);
    assert!(
        !ok && out.is_empty() && problem.contains("there is no command named nonsense."),
        "{problem}"
    );
    let (ok, _, problem) = call(&["contents", "model:@corner-clinic"]);
    assert!(!ok && problem.contains("this is not JSON"), "{problem}");
    let (ok, _, problem) = call(&["contents", "[1]"]);
    assert!(!ok && problem.contains("are a JSON object"), "{problem}");
    let demo = demo();
    let (ok, problem) = program(&["call", "project", "--project", &demo, "--as", "../ann"]);
    assert!(
        !ok && problem.contains("cannot be a person's name"),
        "{problem}"
    );
    let (ok, problem) = program(&["serve", &demo, "--port", "eighty"]);
    assert!(
        !ok && problem.contains("invalid value 'eighty'"),
        "{problem}"
    );
}

#[test]
fn the_command_line_is_read_the_same_whatever_order_its_words_come_in() {
    let demo = demo();
    // A flag may come before the command's name.
    let before = Command::new(PROGRAM)
        .args(["call", "--as", "ann", "--project", &demo, "project"])
        .output()
        .unwrap();
    let (_, after, _) = call(&["project"]);
    assert!(before.status.success());
    assert_eq!(String::from_utf8_lossy(&before.stdout), after);
    // A flag is never taken for the command's name, nor a word too many let pass.
    let (ok, problem) = program(&["call", "--project", &demo]);
    assert!(!ok && problem.contains("<NAME>"), "{problem}");
    let (ok, problem) = program(&["call", "project", "{}", "more", "--project", &demo]);
    assert!(
        !ok && problem.contains("unexpected argument 'more'"),
        "{problem}"
    );
    // `serve` sees its project wherever the port is said.
    let (ok, problem) = program(&["serve", "--port", "eighty", &demo]);
    assert!(
        !ok && problem.contains("invalid value 'eighty'"),
        "{problem}"
    );
    let (ok, problem) = program(&["serve", "--port", "1", "no-such-project"]);
    assert!(!ok && problem.contains("no-such-project"), "{problem}");
    // A project is named once.
    let (ok, problem) = program(&["mcp", &demo, "--project", &demo]);
    assert!(!ok && problem.contains("once"), "{problem}");
    // A mistyped form is not a project to open a window on.
    let (ok, problem) = program(&["rendr"]);
    assert!(
        !ok && problem.contains("there is no project at `rendr`"),
        "{problem}"
    );
    let (ok, problem) = program(&["rendr", "model:@corner-clinic", "map"]);
    assert!(!ok && problem.contains("render"), "{problem}");
}

#[test]
fn a_file_in_a_fetched_repository_is_named_by_its_source_and_version() {
    let (_, out, _) = call(&["library"]);
    let library: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(
        library["ids"][0]["files"][0],
        "phase@v0.13.0:schemas/core/control.schema.yaml"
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
    // The text is written as Markdown, each name a link a document can keep.
    let (ok, printed, _) = run(&["model:@corner-clinic", "text"]);
    assert!(ok && printed.starts_with("## People\n"), "{printed}");
    assert!(printed.contains("### [Daytime surgery](@corner-clinic#svc-day-surgery)\n"));
    // A grid is neither, and a render with no target is told how.
    let (ok, _, problem) = run(&["model:@corner-clinic", "matrix"]);
    assert!(
        !ok && problem.contains("is neither a picture nor a text"),
        "{problem}"
    );
    let (ok, _, problem) = run(&[]);
    assert!(!ok && problem.contains("<TARGET>"), "{problem}");
}

/// Northvale, the large example, which these tests only read.
fn northvale() -> String {
    format!("{}/../../examples/northvale", env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn a_large_model_is_rendered_folded_and_all_of_it_when_asked() {
    let run = |arguments: &[&str]| {
        let out = Command::new(PROGRAM)
            .args(["render", "model:@northvale-home-first", "flow"])
            .args(arguments)
            .args(["--project", &northvale(), "--as", "ann"])
            .output()
            .unwrap();
        (
            out.status.success(),
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
        )
    };
    let boxes = |svg: &str| svg.matches("data-element=").count();
    // With nothing said, every package is one box.
    let (ok, folded, _) = run(&[]);
    assert!(ok && folded.contains("data-element=\"package::Operations\""));
    // Asked for all of it, it is all drawn.
    let (ok, whole, _) = run(&[r#"{"shut": []}"#]);
    assert!(ok && boxes(&whole) > 10 * boxes(&folded));
    // With nothing to fold it is listed, which `render` does not write, and says how to draw.
    let (ok, _, problem) = run(&[r#"{"group": ""}"#]);
    assert!(
        !ok && problem.contains("Listed, not drawn") && problem.contains(r#"{"shut": []}"#),
        "{problem}"
    );
}

#[test]
fn the_page_a_browser_is_given_is_the_one_in_the_program() {
    let serving = Serving::start();
    let get = |path: &str| ureq::get(&serving.url(path)).call();
    let mut page = get("/").unwrap();
    let page = page.body_mut().read_to_string().unwrap();
    // The page names its script, and the program has that too, and says what it is.
    let script = page.split('"').find(|part| part.ends_with(".js"));
    let script = script.expect("the page names its script");
    let answered = get(script.trim_start_matches('.')).unwrap();
    let kind = answered.headers().get("content-type").unwrap();
    assert_eq!(kind.to_str().unwrap(), "text/javascript");
    // What is no file of the page is not found.
    let missing = get("/no-such-file.js").unwrap_err();
    assert!(matches!(missing, ureq::Error::StatusCode(404)), "{missing}");
}

/// Reads a file of the repository, named from its root.
fn of_the_repository(path: &str) -> String {
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path);
    std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()))
}

#[test]
fn a_codespace_is_set_up_to_pass_on_the_port_the_page_is_served_at() {
    // Where `serve` puts the page when it is not told where.
    let help = Command::new(PROGRAM)
        .args(["serve", "--help"])
        .output()
        .unwrap();
    let help = String::from_utf8_lossy(&help.stdout);
    assert!(help.contains("[default: 8796]"), "{help}");
    // The script that starts it in a codespace serves it there, for the codespace's person.
    let start = of_the_repository("codespace/start.sh");
    assert!(start.contains("GULLIVER_BENCH_PORT:-8796"));
    assert!(start.contains(r#"--as "$GITHUB_USER""#));
    // The image carries that script under the name each configuration runs, and each
    // configuration passes that port on to the person's browser.
    let image = of_the_repository("codespace/Dockerfile");
    assert!(image.contains("start.sh /usr/local/bin/gulliver-bench-in-a-codespace"));
    for configuration in [
        "codespace/devcontainer.json",
        ".devcontainer/devcontainer.json",
    ] {
        let read: Value = serde_json::from_str(&of_the_repository(configuration)).unwrap();
        assert_eq!(read["forwardPorts"], json!([8796]), "{configuration}");
        assert!(
            read["portsAttributes"]["8796"].is_object(),
            "{configuration}"
        );
        let starts = read["postStartCommand"].as_str().unwrap();
        assert!(
            starts.starts_with("gulliver-bench-in-a-codespace "),
            "{configuration}"
        );
    }
}

#[test]
fn with_no_project_named_the_program_still_looks_at_a_folder_and_says_what_needs_one() {
    // Started where no folder above holds a project file, and with none named.
    let nowhere = std::env::temp_dir();
    let run = |words: &[&str]| {
        let out = Command::new(PROGRAM)
            .current_dir(&nowhere)
            .args(words)
            .output()
            .unwrap();
        let said = [out.stdout, out.stderr].concat();
        (
            out.status.success(),
            String::from_utf8_lossy(&said).to_string(),
        )
    };
    let folder = json!({ "folder": demo() }).to_string();
    let (ok, survey) = run(&["call", "survey", &folder]);
    assert!(ok, "{survey}");
    let survey: Value = serde_json::from_str(&survey).unwrap();
    assert!(survey["project"].as_str().unwrap().ends_with("bench.yaml"));
    assert_eq!(survey["entries"][0]["entry"], "models/*.model.yaml");
    // A command about the open project says there is none, and how to have one.
    let (ok, refused) = run(&["call", "library"]);
    assert!(!ok && refused.contains("no project is open"), "{refused}");
    // A command that is about no project answers as ever.
    let (ok, table) = run(&["call", "commands"]);
    assert!(ok && table.contains("new-project"));
}

/// Copies the demo project into a folder of this test's own, without anybody's changes. The copy
/// is as deep in the repository as the original, so its library still finds PHASe.
#[cfg(unix)]
fn demo_of_my_own(name: &str) -> std::path::PathBuf {
    let target = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .parent()
        .unwrap();
    let mine = target.join(format!("corner-clinic-{name}"));
    let _ = std::fs::remove_dir_all(&mine);
    let copied = Command::new("rsync")
        .args(["-a", "--exclude", "changes", "--exclude", "variants"])
        .arg(format!("{}/", demo()))
        .arg(&mine)
        .status()
        .unwrap();
    assert!(copied.success());
    mine
}

/// A program that stands for Claude Code: it writes down how it was run and what it was told, keeps
/// a view through the bench as an agent would, and says a line.
#[cfg(unix)]
const STAND_IN: &str = r#"#!/bin/sh
echo "$@" > "$STAND_IN_NOTES/options"
cat > "$STAND_IN_NOTES/told"
"$STAND_IN_BENCH" call save-view --project "$GULLIVER_BENCH_PROJECT" --as "$GULLIVER_BENCH_PERSON" \
  '{"title": "Services", "prompt": "all the services",
    "view": {"target": "model:@corner-clinic", "select": {"form": {"classes": ["Service"]}}}}' > /dev/null
echo "Kept Services: the four services."
"#;

#[cfg(unix)]
#[test]
fn asked_in_words_the_bench_runs_an_agent_and_says_what_it_kept() {
    use std::os::unix::fs::PermissionsExt;
    let project = demo_of_my_own("asking");
    let notes = project.join("notes");
    std::fs::create_dir_all(&notes).unwrap();
    let agent = notes.join("agent");
    std::fs::write(&agent, STAND_IN).unwrap();
    std::fs::set_permissions(&agent, std::fs::Permissions::from_mode(0o755)).unwrap();
    let ask = |agent: &std::path::Path| {
        let asked =
            json!({"prompt": "all the services", "wait": "yes", "target": "model:@corner-clinic"});
        Command::new(PROGRAM)
            .args(["call", "ask", &asked.to_string()])
            .args(["--project", project.to_str().unwrap(), "--as", "ann"])
            .env("GULLIVER_BENCH_ASKER", agent)
            .env("STAND_IN_NOTES", &notes)
            .env("STAND_IN_BENCH", PROGRAM)
            .output()
            .unwrap()
    };

    let out = ask(&agent);
    let answer: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(answer["stage"], "answered", "{answer}");
    assert_eq!(answer["said"], "Kept Services: the four services.");
    // What was kept is what is new among the person's own views, whatever the agent says.
    assert_eq!(
        answer["kept"],
        json!([{"variant": "draft", "name": "services"}])
    );

    // The agent was told the request and the skill, on its input, and given only the bench's tools
    // that read and the one that keeps a view.
    let read = |file: &str| std::fs::read_to_string(notes.join(file)).unwrap();
    let told = read("told");
    assert!(told.contains("The request: all the services") && told.contains("making-a-view"));
    assert!(told.contains("model:@corner-clinic"));
    let options = read("options");
    assert!(options.contains("--strict-mcp-config") && options.contains("--tools  --allowedTools"));
    assert!(
        options.contains("mcp__bench__save-view") && options.contains("mcp__bench__selectable")
    );
    assert!(!options.contains("mcp__bench__change") && !options.contains("mcp__bench__adopt"));
    assert!(options.contains(r#""args":["mcp""#) && options.contains(r#""--as","ann"]"#));

    // With no program to ask, the bench says so and nothing is started.
    let out = ask(&notes.join("nobody"));
    assert!(!out.status.success());
    let refused =
        String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr);
    assert!(refused.contains("could not be started"), "{refused}");
}
