//! B0, the frame (DESIGN.md §12): the project file, the library by package, the one table of
//! commands reached the same way by every front end, and the rule that the bench writes in two
//! places only.

use bench_core::{Bench, Command, Error, guide, mcp};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const PERSON: &str = "tester";

fn demo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/corner-clinic")
}

/// A copy of Corner Clinic that a test may do anything to. It is put two folders below the
/// repository, as the original is, so that its library still finds PHASe beside the repository.
fn copy(name: &str) -> PathBuf {
    fn all(from: &Path, to: &Path) {
        std::fs::create_dir_all(to).unwrap();
        for entry in std::fs::read_dir(from).unwrap().flatten() {
            let (path, target) = (entry.path(), to.join(entry.file_name()));
            if path.is_dir() {
                all(&path, &target)
            } else {
                std::fs::copy(&path, &target).map(|_| ()).unwrap()
            }
        }
    }
    let to = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .parent()
        .unwrap()
        .join(format!("corner-clinic-{name}"));
    let _ = std::fs::remove_dir_all(&to);
    all(&demo(), &to);
    to
}

/// Every file under a folder with what is in it.
fn files(root: &Path) -> BTreeMap<String, Vec<u8>> {
    fn walk(root: &Path, at: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        for entry in std::fs::read_dir(at).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(root, &path, out)
            } else {
                out.insert(
                    path.strip_prefix(root)
                        .unwrap()
                        .to_string_lossy()
                        .replace('\\', "/"),
                    std::fs::read(&path).unwrap(),
                );
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(root, root, &mut out);
    out
}

/// Arguments that make each command do its work, so a test can run the whole table.
fn example(command: Command) -> Vec<Value> {
    match command {
        Command::Contents | Command::Views => vec![
            json!({ "target": "model:@corner-clinic" }),
            json!({ "target": "schema:@phase" }),
        ],
        Command::View => vec![
            json!({ "target": "model:@corner-clinic" }),
            json!({ "target": "model:@corner-clinic", "view": "map" }),
            json!({ "target": "schema:@phase", "view": "matrix" }),
        ],
        Command::Thing => vec![
            json!({ "target": "model:@corner-clinic", "id": "svc-day-surgery" }),
            json!({ "target": "schema:@phase", "id": "Service" }),
        ],
        Command::Guide => vec![Value::Null, json!({ "topic": "where-files-go" })],
        Command::Project | Command::Library | Command::Stamp | Command::Commands => {
            vec![Value::Null]
        }
    }
}

#[test]
fn the_bench_writes_in_two_places_only() {
    let project = copy("two-places");
    let before = files(&project);
    let bench = Bench::open(&project).unwrap();
    for &command in Command::ALL {
        for arguments in example(command) {
            bench
                .call(PERSON, command, &arguments)
                .unwrap_or_else(|problem| panic!("{command}: {problem}"));
        }
    }
    let after = files(&project);
    let allowed = |path: &str| {
        path.starts_with(&format!("changes/{PERSON}/")) || path.starts_with("variants/")
    };
    for (path, content) in &after {
        assert!(
            allowed(path) || before.get(path) == Some(content),
            "{path} was written, and it is neither in changes/{PERSON}/ nor in variants/"
        );
    }
    for path in before.keys() {
        assert!(after.contains_key(path), "{path} was removed");
    }
}

#[test]
fn a_project_file_says_what_the_project_is_and_where_things_are() {
    let bench = Bench::open(&demo().join("bench.yaml")).unwrap();
    let project = bench.call(PERSON, Command::Project, &Value::Null).unwrap();
    assert_eq!(project["title"], "Corner Clinic");
    assert_eq!(project["person"], PERSON);
    assert_eq!(project["variant"], "common");
    let places: Vec<(&str, bool)> = project["places"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| (p["path"].as_str().unwrap(), p["there"].as_bool().unwrap()))
        .collect();
    assert_eq!(
        places,
        [
            ("bench.yaml", true),
            ("gulliver.yaml", true),
            ("legend.yaml", true),
            ("tests/", true),
            ("variants", false),
            ("changes/tester", false)
        ]
    );
    // The folder that holds a project file opens it too.
    assert_eq!(
        Bench::open(&demo())
            .unwrap()
            .call(PERSON, Command::Project, &Value::Null)
            .unwrap()["title"],
        "Corner Clinic"
    );
}

#[test]
fn a_project_file_that_is_wrong_says_how() {
    let project = copy("wrong-file");
    std::fs::write(
        project.join("bench.yaml"),
        "title: x\nlibary: gulliver.yaml\n",
    )
    .unwrap();
    let misspelt = Bench::open(&project).err().unwrap();
    assert!(
        matches!(&misspelt, Error::Project(why)
            if why.contains("libary") && why.contains("A project file may say")),
        "{misspelt:?}"
    );
    std::fs::write(
        project.join("bench.yaml"),
        "library: models/interest.model.yaml\n",
    )
    .unwrap();
    let misnamed = Bench::open(&project).err().unwrap();
    assert!(
        matches!(&misnamed, Error::Project(why)
            if why.contains("must name a file called gulliver.yaml")),
        "{misnamed:?}"
    );
    // A project file that is not there is a different kind of error from one that is wrong.
    let absent = Bench::open(&project.join("nowhere")).err().unwrap();
    assert!(
        matches!(&absent, Error::NotFound(why) if why.contains("cannot open the project file")),
        "{absent:?}"
    );
}

#[test]
fn the_library_lists_every_schema_and_model_with_its_files() {
    let bench = Bench::open(&demo()).unwrap();
    let library = bench.call(PERSON, Command::Library, &Value::Null).unwrap();
    let ids: Vec<(&str, usize)> = library["ids"]
        .as_array()
        .unwrap()
        .iter()
        .map(|id| {
            (
                id["target"].as_str().unwrap(),
                id["files"].as_array().unwrap().len(),
            )
        })
        .collect();
    assert_eq!(ids, [("schema:@phase", 8), ("model:@corner-clinic", 5)]);
    let model = &library["ids"][1];
    assert_eq!(
        model["files"][0], "models/control.model.yaml",
        "a file is named from the project's folder"
    );
    assert_eq!(library["tests"], json!(["tests/corner-clinic.test.yaml"]));
    assert_eq!(library["skipped"], json!([]));
}

#[test]
fn a_model_and_a_schema_are_listed_by_package() {
    let bench = Bench::open(&demo()).unwrap();
    let packages = |target: &str| -> Vec<(String, usize)> {
        let contents = bench
            .call(PERSON, Command::Contents, &json!({ "target": target }))
            .unwrap();
        contents["packages"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| {
                (
                    p["name"].as_str().unwrap().to_string(),
                    p["things"].as_array().unwrap().len(),
                )
            })
            .collect()
    };
    let named = |pairs: &[(&str, usize)]| {
        pairs
            .iter()
            .map(|(name, count)| (name.to_string(), *count))
            .collect::<Vec<_>>()
    };
    // An element's package is its class's.
    assert_eq!(
        packages("model:@corner-clinic"),
        named(&[
            ("Control", 3),
            ("Interest", 4),
            ("Operations", 9),
            ("Planning and Investment", 6),
            ("Policy", 3)
        ])
    );
    // All of PHASe's core: 29 classes in seven packages, and Element, which has none, last.
    assert_eq!(
        packages("schema:@phase"),
        named(&[
            ("Control", 6),
            ("Delivery", 2),
            ("Evidence and Research", 2),
            ("Interest", 2),
            ("Operations", 4),
            ("Planning and Investment", 8),
            ("Policy", 5),
            ("No package", 1)
        ])
    );
    let contents = bench
        .call(
            PERSON,
            Command::Contents,
            &json!({ "target": "model:@corner-clinic" }),
        )
        .unwrap();
    assert_eq!(contents["count"], 25);
    let first = &contents["packages"][1]["things"][0];
    assert_eq!(
        (
            first["name"].as_str(),
            first["class"].as_str(),
            first["short"].as_str()
        ),
        (
            Some("A repeat prescription without a visit"),
            Some("Need"),
            Some("need-repeat-prescription")
        )
    );
}

#[test]
fn a_file_that_cannot_be_read_is_left_out_and_the_library_says_so() {
    let project = copy("broken");
    std::fs::write(
        project.join("models/control.model.yaml"),
        "id: corner-clinic\nschemas: [default:@phase]\nelements:\n  - {id: x, type: Nothing\n",
    )
    .unwrap();
    let bench = Bench::open(&project).unwrap();
    let library = bench.call(PERSON, Command::Library, &Value::Null).unwrap();
    let skipped = library["skipped"][0].as_str().unwrap();
    assert!(
        skipped.contains("control.model.yaml") && skipped.contains("line 4"),
        "{skipped}"
    );
    assert_eq!(library["ids"][1]["files"].as_array().unwrap().len(), 4);
    assert_eq!(
        bench
            .call(
                PERSON,
                Command::Contents,
                &json!({ "target": "model:@corner-clinic" })
            )
            .unwrap()["count"],
        22,
        "the rest is still read"
    );
}

#[test]
fn a_call_without_what_it_needs_is_told_how() {
    let bench = Bench::open(&demo()).unwrap();
    let wrong =
        |command: Command, arguments: Value| bench.call(PERSON, command, &arguments).unwrap_err();
    // What is wrong comes first, then how the command is used.
    let missing = wrong(Command::Contents, Value::Null);
    assert!(
        matches!(&missing, Error::Invalid(why)
            if why.starts_with("contents needs `target`.")
                && why.contains("gulliver-bench call contents '{\"target\": \"…\"}'")),
        "{missing:?}"
    );
    let not_a_target = wrong(Command::Contents, json!({ "target": "corner-clinic" }));
    assert!(
        matches!(&not_a_target, Error::Invalid(why) if why.contains("is not a target")),
        "{not_a_target:?}"
    );
    let stray = wrong(Command::Library, json!({ "variant": "x" }));
    assert!(
        matches!(&stray, Error::Invalid(why)
            if why.starts_with("`variant` is not an argument of library.")),
        "{stray:?}"
    );
}

#[test]
fn a_command_is_named_in_lower_case_and_any_other_name_is_refused() {
    for &command in Command::ALL {
        let name = command.to_string();
        assert_eq!(name, name.to_lowercase());
        assert_eq!(
            name.parse(),
            Ok(command),
            "{name} is read back as it is written"
        );
        assert_eq!(
            json!(command),
            json!(name),
            "and is written so in an answer"
        );
    }
    // A name that is no command is its own kind of error, and lists the commands there are.
    let no_command = "nonsense".parse::<Command>().unwrap_err();
    assert_eq!(
        no_command,
        Error::NoSuchCommand {
            name: "nonsense".into()
        }
    );
    assert!(no_command.to_string().contains("contents"), "{no_command}");
    assert!(
        "Contents".parse::<Command>().is_err(),
        "a name is as it is written, to the letter"
    );
}

#[test]
fn the_person_is_an_argument_and_must_be_a_name() {
    let bench = Bench::open(&demo()).unwrap();
    assert_eq!(
        bench.call("ann", Command::Project, &Value::Null).unwrap()["places"]
            .as_array()
            .unwrap()
            .last()
            .unwrap()["path"],
        "changes/ann"
    );
    for name in ["", "../ann", "a/b", ".hidden", "ann smith"] {
        let refused = bench
            .call(name, Command::Project, &Value::Null)
            .unwrap_err();
        assert!(
            matches!(&refused, Error::Invalid(why) if why.contains("cannot be a person's name")),
            "{name}: {refused:?}"
        );
    }
}

#[test]
fn the_library_follows_the_files() {
    let project = copy("follows");
    let bench = Bench::open(&project).unwrap();
    let count = || {
        bench
            .call(
                PERSON,
                Command::Contents,
                &json!({ "target": "model:@corner-clinic" }),
            )
            .unwrap()["count"]
            .as_u64()
            .unwrap()
    };
    let stamp = || bench.call(PERSON, Command::Stamp, &Value::Null).unwrap()["stamp"].clone();
    let (before, was) = (count(), stamp());
    assert_eq!(stamp(), was, "nothing changed, so the stamp is the same");
    let file = project.join("models/control.model.yaml");
    let text = std::fs::read_to_string(&file).unwrap();
    let added =
        "  - {id: owner-senior-partner, type: Owner, properties: {name: [\"Senior partner\"]}}\n";
    std::fs::write(&file, text + added).unwrap();
    assert_ne!(stamp(), was);
    assert_eq!(count(), before + 1);
}

#[test]
fn every_command_says_what_it_is_for_and_the_guide_names_it() {
    let guide: String = guide::TOPICS.iter().map(|(_, text)| *text).collect();
    for command in Command::ALL {
        assert!(command.about().ends_with('.'), "{command}");
        assert!(
            guide.contains(&format!("`{command}`")),
            "the guide does not mention the command `{command}`"
        );
        let takes = command.takes();
        let mut names: Vec<&str> = takes.iter().map(|argument| argument.name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(
            names.len(),
            takes.len(),
            "{command} names an argument twice"
        );
    }
}

#[test]
fn the_guide_lists_its_topics_and_a_project_may_add_its_own() {
    let project = copy("guide");
    std::fs::create_dir_all(project.join("guide")).unwrap();
    let rules = "---\ntitle: Our rules\nabout: How this clinic names things.\n---\n\n\
                 # Our rules\n\nIds begin with what the thing is.\n";
    std::fs::write(project.join("guide/our-rules.md"), rules).unwrap();
    let bench = Bench::open(&project).unwrap();
    let topics = bench.call(PERSON, Command::Guide, &Value::Null).unwrap();
    let names: Vec<&str> = topics["topics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        names,
        [
            "what-this-is",
            "opening-a-project",
            "the-library-and-packages",
            "views",
            "the-map",
            "selecting",
            "where-files-go",
            "the-command-line",
            "our-rules"
        ]
    );
    assert!(
        topics["topics"]
            .as_array()
            .unwrap()
            .iter()
            .all(|t| !t["title"].as_str().unwrap().is_empty()
                && !t["about"].as_str().unwrap().is_empty())
    );
    let ours = bench
        .call(PERSON, Command::Guide, &json!({ "topic": "our-rules" }))
        .unwrap();
    assert_eq!(
        (ours["title"].as_str(), ours["projects"].as_bool()),
        (Some("Our rules"), Some(true))
    );
    assert!(ours["body"].as_str().unwrap().contains("Ids begin with"));
    let missing = bench
        .call(PERSON, Command::Guide, &json!({ "topic": "nothing" }))
        .unwrap_err();
    assert!(
        matches!(&missing, Error::NotFound(why) if why.contains("what-this-is")),
        "{missing:?}"
    );
}

#[test]
fn an_agent_is_offered_the_same_table_and_gets_the_same_answers() {
    let bench = Bench::open(&demo()).unwrap();
    let ask = |request: Value| mcp::answer(&bench, PERSON, &request);
    let hello = ask(json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": { "protocolVersion": "2025-06-18" },
    }))
    .unwrap();
    assert_eq!(hello["result"]["serverInfo"]["name"], "gulliver-bench");
    assert!(
        ask(json!({ "jsonrpc": "2.0", "method": "notifications/initialized" })).is_none(),
        "a notification is not answered"
    );
    let tools = ask(json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" })).unwrap();
    let offered: Vec<&str> = tools["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    let commands: Vec<String> = Command::ALL.iter().map(Command::to_string).collect();
    assert_eq!(offered, commands);
    assert_eq!(
        tools["result"]["tools"][2]["inputSchema"]["required"],
        json!(["target"])
    );
    // The same command, asked for as a tool and called directly.
    let arguments = json!({ "target": "model:@corner-clinic" });
    let said = ask(json!({
        "jsonrpc": "2.0",
        "id": 3,
        "method": "tools/call",
        "params": { "name": "contents", "arguments": arguments },
    }))
    .unwrap();
    assert_eq!(said["result"]["isError"], false);
    let text: Value =
        serde_json::from_str(said["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(
        text,
        bench.call(PERSON, Command::Contents, &arguments).unwrap()
    );
    let refused = ask(json!({
        "jsonrpc": "2.0",
        "id": 4,
        "method": "tools/call",
        "params": { "name": "contents" },
    }))
    .unwrap();
    assert_eq!(refused["result"]["isError"], true);
    let no_tool = ask(json!({
        "jsonrpc": "2.0",
        "id": 6,
        "method": "tools/call",
        "params": { "name": "nonsense" },
    }))
    .unwrap();
    assert_eq!(no_tool["result"]["isError"], true);
    let why = no_tool["result"]["content"][0]["text"].as_str().unwrap();
    assert!(why.contains("no command named nonsense"), "{why}");
    let unknown = ask(json!({ "jsonrpc": "2.0", "id": 5, "method": "resources/list" })).unwrap();
    assert_eq!(unknown["error"]["code"], -32601);
}
