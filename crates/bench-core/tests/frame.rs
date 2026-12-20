//! B0, the frame (DESIGN.md §12): the project file, the library by package, the one table of
//! commands reached the same way by every front end, and the rule that the bench writes in two
//! places only.

use bench_core::{Bench, Command, Error, guide};
use serde_json::{Value, json};
use std::path::Path;

mod common;
use common::{PERSON, copy, demo, files};

/// Arguments that make each command do its work on the project in `folder`, so a test can run the
/// whole table. Four commands are left to tests of their own: `new-project`, which leaves the
/// bench on another project, and `reveal`, which opens the file manager (`tests/using.rs`); and
/// `ask` and `asked`, which run an agent (the program's `tests/program.rs`).
fn example(command: Command, folder: &Path) -> Vec<Value> {
    match command {
        Command::Open => vec![json!({ "project": folder })],
        Command::Survey => vec![json!({ "folder": folder })],
        Command::NewProject | Command::Reveal | Command::Ask | Command::Asked => vec![],
        Command::Find => vec![json!({ "text": "surgery" })],
        Command::Contents | Command::Views | Command::Selectable => vec![
            json!({ "target": "model:@corner-clinic" }),
            json!({ "target": "schema:@phase" }),
        ],
        Command::View => vec![
            json!({ "target": "model:@corner-clinic" }),
            json!({ "target": "model:@corner-clinic", "view": "map" }),
            json!({ "target": "schema:@phase", "view": "matrix" }),
            json!({ "target": "model:@corner-clinic", "view": "flow", "around": 1,
                    "select": { "form": { "classes": ["Service"] } } }),
        ],
        Command::Thing => vec![
            json!({ "target": "model:@corner-clinic", "id": "svc-day-surgery" }),
            json!({ "target": "schema:@phase", "id": "Service" }),
        ],
        Command::Guide => vec![Value::Null, json!({ "topic": "where-files-go" })],
        Command::NewVariant => {
            vec![json!({ "name": "evening", "about": "Opening in the evening." })]
        }
        Command::Change => {
            let model =
                |change: Value| json!({ "target": "model:@corner-clinic", "change": change });
            vec![
                model(json!({ "do": "add-element", "id": "svc-evening", "class": "Service" })),
                model(json!({ "do": "remove-element", "id": "staff-nurses" })),
                json!({ "target": "schema:@phase", "variant": "evening",
                        "change": { "do": "add-class", "name": "Clinic" } }),
            ]
        }
        Command::Changes | Command::Undo => vec![json!({ "variant": "draft" })],
        Command::Share => vec![json!({ "variant": "evening" })],
        Command::Compact => vec![json!({ "variant": "draft" })],
        // Adopting is the one command that writes common's own files, and only when it is told
        // to (`tests/adopting.rs`). Here it says what it would do, and writes nothing.
        Command::Adopt => vec![json!({ "variant": "evening" })],
        Command::Texts => vec![Value::Null, json!({ "variant": "evening" })],
        Command::NewText => vec![
            json!({ "target": "model:@corner-clinic", "title": "Why" }),
            json!({ "target": "model:@corner-clinic", "variant": "evening", "view": "flow" }),
        ],
        Command::ReadText => vec![json!({ "variant": "draft", "name": "why" })],
        Command::WriteText => vec![json!({ "variant": "draft", "name": "why",
                                           "markdown": "A [surgery](@corner-clinic#svc-day-surgery).\n" })],
        Command::SavedViews => vec![Value::Null, json!({ "variant": "draft" })],
        Command::SaveView => vec![json!({ "title": "Services",
            "view": { "target": "model:@corner-clinic",
                      "select": { "form": { "classes": ["Service"] } } } })],
        Command::RemoveView => vec![json!({ "variant": "draft", "name": "services" })],
        Command::Compare => vec![
            json!({ "to": "evening" }),
            json!({ "from": "evening", "to": "draft", "target": "model:@corner-clinic" }),
        ],
        Command::Check => vec![
            Value::Null,
            json!({ "variant": "evening", "target": "model:@corner-clinic" }),
        ],
        Command::Query => vec![
            json!({ "target": "model:@corner-clinic", "query": "ASK { ?s a default:Service }" }),
        ],
        Command::Digest => vec![json!({ "target": "schema:@phase", "detail": "names" })],
        Command::ReadFile => vec![json!({ "file": "bench.yaml" })],
        Command::WriteFile => vec![json!({ "file": "changes/tester/draft/texts/note.md",
                                           "text": "A note.\n" })],
        Command::Skill => vec![Value::Null, json!({ "name": "querying" })],
        Command::SuggestId => vec![json!({ "target": "model:@corner-clinic",
                                            "class": "Service", "name": "Evening clinic" })],
        Command::Offers => vec![
            json!({ "target": "model:@corner-clinic", "id": "svc-day-surgery" }),
            json!({ "target": "schema:@phase", "id": "Service" }),
        ],
        Command::Project
        | Command::Library
        | Command::Variants
        | Command::Stamp
        | Command::Commands => {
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
        for arguments in example(command, &project) {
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
            ("texts", false),
            ("views", false),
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
            ("Planning and Investment", 7),
            ("Policy", 2)
        ])
    );
    // All of PHASe's core: 28 classes in seven packages, and Element, which has none, last.
    assert_eq!(
        packages("schema:@phase"),
        named(&[
            ("Control", 6),
            ("Delivery", 2),
            ("Evidence and Research", 2),
            ("Interest", 2),
            ("Operations", 4),
            ("Planning and Investment", 8),
            ("Policy", 4),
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
            if why.starts_with("contents cannot be called that way: missing field `target`.")
                && why.contains("gulliver-bench call contents '{\"target\": \"…\"}'")),
        "{missing:?}"
    );
    let not_a_target = wrong(Command::Contents, json!({ "target": "corner-clinic" }));
    assert!(
        matches!(&not_a_target, Error::Invalid(why) if why.contains("is not a target")),
        "{not_a_target:?}"
    );
    let not_an_object = wrong(Command::Contents, json!(["model:@corner-clinic"]));
    assert!(
        matches!(&not_an_object, Error::Invalid(why) if why.contains("an object of names")),
        "{not_an_object:?}"
    );
    let stray = wrong(Command::Library, json!({ "colour": "x" }));
    assert!(
        matches!(&stray, Error::Invalid(why)
            if why.starts_with("library cannot be called that way: unknown field `colour`")),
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
        for argument in &takes {
            assert!(
                argument.about.ends_with('.') && !argument.about.contains('\n'),
                "{command} does not say what `{}` is, in sentences: {:?}",
                argument.name,
                argument.about
            );
        }
        // What `commands` lists is what the command reads: called with nothing, it is refused
        // just when it needs something. `view` needs one of two things, a target or a saved
        // view, so neither is listed as needed and it is refused all the same.
        let one_of_two = *command == Command::View;
        let needs = one_of_two || takes.iter().any(|argument| argument.needed);
        let refused = Bench::open(&demo())
            .unwrap()
            .call(PERSON, *command, &Value::Null)
            .is_err();
        assert_eq!(refused, needs, "{command}");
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
            "installing",
            "opening-a-project",
            "in-a-codespace",
            "the-library-and-packages",
            "views",
            "the-map",
            "filtering",
            "saved-views",
            "asking-for-a-view",
            "selecting",
            "finding-your-way",
            "variants",
            "editing",
            "sharing",
            "compacting",
            "adopting",
            "comparing",
            "texts",
            "working-with-an-agent",
            "reading-a-check",
            "where-files-go",
            "the-command-line",
            "licences",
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
