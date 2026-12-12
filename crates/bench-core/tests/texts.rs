//! B6, text (DESIGN.md §6, §12): the model told as a story in the order of its map, sent in
//! parts; documents that point at the model, with their links checked; and the texts that
//! mention a thing.

mod common;

use bench_core::{Bench, Command, Error, Part};
use common::{PERSON, copy, demo, files};
use serde_json::{Value, json};
use std::path::Path;

const MODEL: &str = "model:@corner-clinic";
const SCHEMA: &str = "schema:@phase";
/// The variant the tests work in.
const EVENING: &str = "evening";
/// A second person.
const BEN: &str = "ben";

fn call(bench: &Bench, person: &str, command: Command, arguments: Value) -> Value {
    bench
        .call(person, command, &arguments)
        .unwrap_or_else(|problem| panic!("{command}: {problem}"))
}

/// A copy of Corner Clinic with a variant that adds an evening clinic.
fn worked_on(name: &str) -> (Bench, std::path::PathBuf) {
    let project = copy(name);
    let bench = Bench::open(&project).unwrap();
    let about = json!({ "name": EVENING, "about": "Opening in the evening." });
    call(&bench, PERSON, Command::NewVariant, about);
    let evening = json!({ "do": "add-element", "id": "svc-evening", "class": "Service",
                          "properties": { "name": ["Evening clinic"] } });
    change(&bench, evening);
    (bench, project)
}

fn change(bench: &Bench, change: Value) {
    let ask = json!({ "target": MODEL, "variant": EVENING, "change": change });
    call(bench, PERSON, Command::Change, ask);
}

/// Returns the titles of a text's sections, in order.
fn titles(text: &Value) -> Vec<&str> {
    let sections = text["sections"].as_array().unwrap().iter();
    sections
        .map(|section| section["title"].as_str().unwrap())
        .collect()
}

/// Finds a thing of a text by the end of its id.
fn thing<'a>(text: &'a Value, id: &str) -> &'a Value {
    let sections = text["sections"].as_array().unwrap().iter();
    let mut things = sections.flat_map(|section| section["things"].as_array().unwrap());
    let found = things.find(|thing| thing["id"].as_str().unwrap().ends_with(id));
    found.unwrap_or_else(|| panic!("the text has no {id}"))
}

fn text_of(project: &Path, file: &str) -> String {
    String::from_utf8(files(project)[file].clone()).unwrap()
}

fn write(bench: &Bench, person: &str, name: &str, markdown: &str) -> Value {
    let ask = json!({ "variant": EVENING, "name": name, "markdown": markdown });
    call(bench, person, Command::WriteText, ask)
}

/// Returns each problem of an answer as its line and what it says.
fn problems(answer: &Value) -> Vec<(u64, &str)> {
    let problems = answer.as_array().unwrap().iter();
    problems
        .map(|problem| {
            (
                problem["line"].as_u64().unwrap(),
                problem["says"].as_str().unwrap(),
            )
        })
        .collect()
}

#[test]
fn a_model_is_told_in_the_order_of_its_maps_bands() {
    let bench = Bench::open(&demo()).unwrap();
    let text = call(&bench, PERSON, Command::View, json!({ "target": MODEL }));

    assert_eq!(
        (&text["view"], &text["by"]),
        (&json!("text"), &json!("bands"))
    );
    assert_eq!(
        titles(&text),
        [
            "People",
            "What they need, and what bears on it",
            "What is aimed for and proposed",
            "Services",
            "Who does the work, and how",
            "Systems",
            "Not on the map"
        ]
    );
    // Within a band, things are in name order; a link is a plain sentence.
    let services = &text["sections"][3]["things"];
    let names: Vec<&str> = services
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    let mut sorted = names.clone();
    sorted.sort_unstable();
    assert_eq!(names, sorted);
    let surgery = thing(&text, "#svc-day-surgery");
    let said: Vec<(&str, &str)> = surgery["links"]
        .as_array()
        .unwrap()
        .iter()
        .map(|link| {
            (
                link["words"].as_str().unwrap(),
                link["to_name"].as_str().unwrap(),
            )
        })
        .collect();
    assert!(
        said.contains(&("is realised by", "Appointment book")),
        "{said:?}"
    );
    assert!(
        said.contains(&("is owned by", "Practice manager")),
        "{said:?}"
    );
    assert!(said.iter().any(|(words, _)| *words == "serves"), "{said:?}");

    // Every thing of the model is told once, whatever band it is in.
    let contents = call(
        &bench,
        PERSON,
        Command::Contents,
        json!({ "target": MODEL }),
    );
    let listed: usize = contents["packages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["things"].as_array().unwrap().len())
        .sum();
    let told: usize = text["sections"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["things"].as_array().unwrap().len())
        .sum();
    assert_eq!(told, listed);

    // A schema has no bands: it is told package by package.
    let schema = call(&bench, PERSON, Command::View, json!({ "target": SCHEMA }));
    assert_eq!(schema["by"], "packages");
    assert!(titles(&schema).contains(&"Operations"));
    let service = thing(&schema, "#Service");
    assert_eq!(service["links"][0]["words"], "is a kind of");
}

#[test]
fn the_legend_may_say_a_link_in_its_own_words_and_without_one_the_text_is_by_package() {
    let project = copy("text-legend");
    let legend = text_of(&project, "legend.yaml");
    std::fs::write(
        project.join("legend.yaml"),
        format!("{legend}links:\n  realisedBy: rests on\n  serves: serves\n"),
    )
    .unwrap();
    let bench = Bench::open(&project).unwrap();
    let text = call(&bench, PERSON, Command::View, json!({ "target": MODEL }));
    let surgery = thing(&text, "#svc-day-surgery");
    let words: Vec<&str> = surgery["links"]
        .as_array()
        .unwrap()
        .iter()
        .map(|link| link["words"].as_str().unwrap())
        .collect();
    assert!(
        words.contains(&"rests on") && !words.contains(&"is realised by"),
        "{words:?}"
    );

    // A project with no legend: the model is told by package, as a schema is.
    let project = copy("text-no-legend");
    let file = text_of(&project, "bench.yaml").replace("legend: legend.yaml\n", "");
    std::fs::write(project.join("bench.yaml"), file).unwrap();
    let bench = Bench::open(&project).unwrap();
    let text = call(&bench, PERSON, Command::View, json!({ "target": MODEL }));
    assert_eq!(text["by"], "packages");
    assert!(titles(&text).contains(&"Operations"));
}

#[test]
fn the_same_model_gives_the_same_words() {
    // Two benches on two copies of the project, and one of them asked twice.
    let (first, second) = (copy("text-same-a"), copy("text-same-b"));
    let ask = json!({ "target": MODEL });
    let words = |project: &Path| {
        let bench = Bench::open(project).unwrap();
        let once = call(&bench, PERSON, Command::View, ask.clone());
        assert_eq!(call(&bench, PERSON, Command::View, ask.clone()), once);
        once
    };
    assert_eq!(words(&first), words(&second));

    // The same model with its files split another way gives the same words: every element of
    // one file moved into a file of its own.
    let operations = text_of(&second, "models/operations.model.yaml");
    let (head, elements) = operations.split_once("elements:\n").unwrap();
    let at = elements.match_indices("\n  - {id: ").nth(1).unwrap().0 + 1;
    let (kept, moved) = elements.split_at(at);
    std::fs::write(
        second.join("models/operations.model.yaml"),
        format!("{head}elements:\n{kept}"),
    )
    .unwrap();
    std::fs::write(
        second.join("models/operations-more.model.yaml"),
        format!("{head}elements:\n{moved}"),
    )
    .unwrap();
    assert_eq!(words(&second), words(&first));
}

#[test]
fn a_text_arrives_in_reading_order_section_by_section() {
    let bench = Bench::open(&demo()).unwrap();
    let ask = json!({ "target": MODEL });
    let whole = call(&bench, PERSON, Command::View, ask.clone());
    let parts: Vec<Part> = bench
        .call_in_parts(PERSON, Command::View, &ask)
        .unwrap()
        .map(|part| part.unwrap())
        .collect();

    // The beginning, a part for each section in order, and the end: together, the whole answer.
    let mut parts = parts.into_iter();
    let Some(Part::Begin { answer }) = parts.next() else {
        panic!("a text begins");
    };
    let mut gathered = json!(answer);
    assert_eq!(gathered["sections"], json!([]));
    let mut ended = false;
    for part in parts {
        assert!(!ended, "nothing follows the end");
        match part {
            Part::Section { section } => gathered["sections"]
                .as_array_mut()
                .unwrap()
                .push(json!(section)),
            Part::End => ended = true,
            other => panic!("{other:?} in the middle of a text"),
        }
    }
    assert!(ended);
    assert_eq!(gathered, whole);

    // A picture is one part, whole, and so is any other command's answer.
    let one = |command: Command, ask: Value| -> Vec<Part> {
        let parts = bench.call_in_parts(PERSON, command, &ask).unwrap();
        parts.map(|part| part.unwrap()).collect()
    };
    let picture = one(Command::View, json!({ "target": MODEL, "view": "flow" }));
    assert!(matches!(picture.as_slice(), [Part::Whole { answer }] if answer["kind"] == "picture"));
    assert!(matches!(
        one(Command::Variants, Value::Null).as_slice(),
        [Part::Whole { .. }]
    ));
    // A call that is refused gives its error, and nothing else.
    let mut refused = bench
        .call_in_parts(
            PERSON,
            Command::View,
            &json!({ "target": "model:@nothing" }),
        )
        .unwrap();
    assert!(matches!(refused.next(), Some(Err(Error::NotFound(_)))));
    assert!(refused.next().is_none());
}

#[test]
fn a_text_is_started_from_what_is_on_screen_and_is_the_persons_from_then_on() {
    let (bench, project) = worked_on("text-new");
    let before = files(&project);
    let ask = json!({ "target": MODEL, "variant": EVENING, "title": "Why evening opening" });
    let made = call(&bench, PERSON, Command::NewText, ask.clone());
    let file = format!("changes/{PERSON}/{EVENING}/texts/why-evening-opening.md");
    assert_eq!(
        made,
        json!({ "variant": EVENING, "name": "why-evening-opening", "file": file })
    );

    // It is the one file written, and begins as the text that was on screen, each name a link.
    let after = files(&project);
    let new: Vec<&String> = after
        .keys()
        .filter(|path| !before.contains_key(*path))
        .collect();
    assert_eq!(new, [&file]);
    let written = text_of(&project, &file);
    assert!(
        written.starts_with(
            "---\ntitle: Why evening opening\nview: text of @corner-clinic\n---\n\n## People\n"
        ),
        "{written}"
    );
    assert!(
        written.contains("### [Evening clinic](@corner-clinic#svc-evening)\n\nService\n"),
        "{written}"
    );
    assert!(
        written.contains("- is realised by [Appointment book](@corner-clinic#sys-appointments)\n"),
        "{written}"
    );

    // Read, it says nothing is wrong: every link is to a thing that is there.
    let name = json!({ "variant": EVENING, "name": "why-evening-opening" });
    let read = call(&bench, PERSON, Command::ReadText, name);
    assert_eq!(
        (&read["title"], &read["whose"], &read["change"]),
        (
            &json!("Why evening opening"),
            &json!("mine"),
            &json!("added")
        )
    );
    assert_eq!(read["made_from"], "text of @corner-clinic");
    assert_eq!(read["problems"], json!([]));
    assert_eq!(read["markdown"], written);
    let html = read["html"].as_str().unwrap();
    assert!(html.contains(r#"<a class="thing" data-thing="https://humphries.tech/bench/model/corner-clinic#svc-evening" data-target="model:@corner-clinic">Evening clinic</a>"#), "{html}");
    assert!(
        !html.contains("title: Why"),
        "what the text says of itself is not part of its text"
    );

    // The bench does not write over it.
    let again = bench.call(PERSON, Command::NewText, &ask).unwrap_err();
    assert!(
        matches!(&again, Error::Invalid(why) if why.contains("does not write over")),
        "{again}"
    );
    assert_eq!(text_of(&project, &file), written);

    // A text made of a picture shows the picture; one cannot be made of tables.
    let flow = json!({ "target": MODEL, "variant": EVENING, "view": "flow", "name": "the-flow" });
    call(&bench, PERSON, Command::NewText, flow);
    let flow = call(
        &bench,
        PERSON,
        Command::ReadText,
        json!({ "variant": EVENING, "name": "the-flow" }),
    );
    assert!(
        flow["markdown"]
            .as_str()
            .unwrap()
            .ends_with("](view:flow)\n")
    );
    let ask_for = flow["html"].as_str().unwrap();
    assert!(ask_for.contains(r#"<span class="view" data-ask="{&quot;target&quot;:&quot;model:@corner-clinic&quot;,&quot;variant&quot;:&quot;evening&quot;,&quot;view&quot;:&quot;flow&quot;}">"#), "{ask_for}");
    assert_eq!(flow["problems"], json!([]));
    let tables = json!({ "target": MODEL, "variant": EVENING, "view": "table" });
    assert!(matches!(
        bench.call(PERSON, Command::NewText, &tables),
        Err(Error::Invalid(_))
    ));

    // Looking at common, a text goes into the person's draft.
    let of_common = json!({ "target": SCHEMA, "title": "The schema" });
    let made = call(&bench, PERSON, Command::NewText, of_common);
    assert_eq!(
        (&made["variant"], &made["name"]),
        (&json!("draft"), &json!("the-schema"))
    );
}

#[test]
fn a_link_to_something_removed_is_reported() {
    let (bench, project) = worked_on("text-links");
    let markdown = "---\ntitle: Why\nview: flow of @corner-clinic\n---\n\
        The [evening clinic](@corner-clinic#svc-evening) is staffed by\n\
        the [nurses](@corner-clinic#staff-nurses).\n\n\
        ![The flow](view:flow)\n";
    let written = write(&bench, PERSON, "why", markdown);
    assert_eq!(written["problems"], json!([]));
    assert_eq!(written["title"], "Why");

    // The nurses are removed from the variant: the text now points at nothing, on line 6.
    change(
        &bench,
        json!({ "do": "remove-element", "id": "staff-nurses" }),
    );
    let name = json!({ "variant": EVENING, "name": "why" });
    let read = call(&bench, PERSON, Command::ReadText, name.clone());
    assert_eq!(
        problems(&read["problems"]),
        [(
            6,
            "`@corner-clinic#staff-nurses`: `staff-nurses` is not in `corner-clinic` in this version."
        )]
    );
    let file = format!("changes/{PERSON}/{EVENING}/texts/why.md");
    assert_eq!(
        (&read["problems"][0]["text"], &read["problems"][0]["file"]),
        (&json!("why"), &json!(file))
    );
    assert!(
        read["html"]
            .as_str()
            .unwrap()
            .contains(r#"<span class="missing""#)
    );

    // It is reported beside the model's own checks, and the list of texts counts it.
    let changes = call(
        &bench,
        PERSON,
        Command::Changes,
        json!({ "variant": EVENING }),
    );
    assert_eq!(problems(&changes["texts"]), problems(&read["problems"]));
    let texts = call(
        &bench,
        PERSON,
        Command::Texts,
        json!({ "variant": EVENING }),
    );
    assert_eq!(texts["texts"][0]["problems"], 1);

    // Put back, nothing is wrong again.
    change(&bench, json!({ "do": "put-back", "id": "staff-nurses" }));
    assert_eq!(
        call(&bench, PERSON, Command::ReadText, name)["problems"],
        json!([])
    );

    // What else can point at nothing: a schema or model that is not there, a view that is
    // not, a view that needs a thing, a picture that is no view, and a link that is not to
    // the web. Each says its line.
    let wrong = "A [thing](@nowhere#a).\n\n![a](view:nothing)\n\n![b](view:neighbourhood)\n\n\
        ![c](https://example.org/c.png)\n\n[d](javascript:alert(1))\n\n[e](https://example.org)\n\n\
        ![f](view:flow)\n";
    let read = write(&bench, PERSON, "wrong", wrong);
    let found = problems(&read["problems"]);
    let lines: Vec<u64> = found.iter().map(|(line, _)| *line).collect();
    assert_eq!(lines, [1, 3, 5, 7, 9, 13], "{found:?}");
    assert!(
        found[0].1.contains("there is no schema or model `nowhere`"),
        "{found:?}"
    );
    assert!(
        found[5].1.contains("does not say which schema or model"),
        "{found:?}"
    );
    let html = read["html"].as_str().unwrap();
    assert!(
        html.contains(
            r#"<a href="https://example.org" target="_blank" rel="noopener noreferrer">e</a>"#
        ),
        "{html}"
    );
    assert!(
        !html.contains("javascript:") || !html.contains("href=\"javascript"),
        "{html}"
    );
    let _ = project;
}

#[test]
fn a_thing_lists_the_texts_that_mention_it() {
    let (bench, _) = worked_on("text-mentions");
    let markdown = "---\ntitle: Why evening opening\n---\n\
        The [evening clinic](@corner-clinic#svc-evening).\n\n\
        Again, the [clinic](@corner-clinic#svc-evening) and the\n\
        [surgery](@corner-clinic#svc-day-surgery).\n";
    write(&bench, PERSON, "why", markdown);
    let thing = |id: &str, variant: &str| {
        let ask = json!({ "target": MODEL, "variant": variant, "id": id });
        call(&bench, PERSON, Command::Thing, ask)
    };

    let evening = thing("svc-evening", EVENING);
    assert_eq!(
        evening["mentioned"],
        json!([
            { "text": "why", "title": "Why evening opening", "line": 4 },
            { "text": "why", "title": "Why evening opening", "line": 6 },
        ])
    );
    // A thing says how a text links to it.
    assert_eq!(
        evening["link"],
        "[Evening clinic](@corner-clinic#svc-evening)"
    );
    assert_eq!(
        thing("svc-day-surgery", EVENING)["mentioned"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(thing("staff-gps", EVENING)["mentioned"], json!([]));
    // The text is the variant's: in common the surgery is mentioned nowhere.
    assert_eq!(thing("svc-day-surgery", "common")["mentioned"], json!([]));
}

#[test]
fn a_text_is_shared_and_adopted_with_its_variant() {
    let (bench, project) = worked_on("text-shared");
    let markdown = "---\ntitle: Why\n---\nThe [evening clinic](@corner-clinic#svc-evening).\n";
    write(&bench, PERSON, "why", markdown);
    let listed = |person: &str, variant: &str| {
        let texts = call(
            &bench,
            person,
            Command::Texts,
            json!({ "variant": variant }),
        );
        let texts = texts["texts"].as_array().unwrap().clone();
        let summary = |text: &Value| {
            let word = |name: &str| text[name].as_str().unwrap_or("-").to_string();
            (word("name"), word("whose"), word("change"))
        };
        texts.iter().map(summary).collect::<Vec<_>>()
    };
    let row = |name: &str, whose: &str, change: &str| {
        (name.to_string(), whose.to_string(), change.to_string())
    };
    assert_eq!(listed(PERSON, EVENING), [row("why", "mine", "added")]);
    // Until it is shared, it is the person's alone.
    let stamp_before = call(
        &bench,
        PERSON,
        Command::Stamp,
        json!({ "variant": EVENING }),
    );

    call(
        &bench,
        PERSON,
        Command::Share,
        json!({ "variant": EVENING }),
    );
    assert!(
        project
            .join(format!("variants/{EVENING}/texts/why.md"))
            .is_file()
    );
    assert!(!project.join(format!("changes/{PERSON}/{EVENING}")).exists());
    assert_eq!(listed(BEN, EVENING), [row("why", "variant", "added")]);
    assert_eq!(listed(BEN, "common"), []);

    // Ben writes it his way: his file stands in place of the shared one, for him.
    write(
        &bench,
        BEN,
        "why",
        "---\ntitle: Why, by Ben\n---\nThe [clinic](@corner-clinic#svc-evening).\n",
    );
    assert_eq!(listed(BEN, EVENING), [row("why", "mine", "added")]);
    assert_eq!(listed(PERSON, EVENING), [row("why", "variant", "added")]);
    let read = |person: &str| {
        call(
            &bench,
            person,
            Command::ReadText,
            json!({ "variant": EVENING, "name": "why" }),
        )
    };
    assert_eq!(
        (&read(BEN)["title"], &read(PERSON)["title"]),
        (&json!("Why, by Ben"), &json!("Why"))
    );
    // The stamp follows the texts: a page that asks sees that something was written.
    let stamp_after = call(
        &bench,
        PERSON,
        Command::Stamp,
        json!({ "variant": EVENING }),
    );
    assert_ne!(stamp_before["stamp"], stamp_after["stamp"]);

    // Adopted, the shared text is common's.
    let adopted = call(
        &bench,
        PERSON,
        Command::Adopt,
        json!({ "variant": EVENING, "write": "yes" }),
    );
    assert_eq!(adopted["outcome"], "adopted");
    let files_written = adopted["files"].as_array().unwrap();
    assert!(
        files_written.contains(&json!({ "file": "texts/why.md", "how": "new" })),
        "{files_written:?}"
    );
    assert_eq!(text_of(&project, "texts/why.md"), markdown);
    assert!(!project.join(format!("variants/{EVENING}")).exists());
    assert_eq!(listed(PERSON, "common"), [row("why", "common", "-")]);
    assert_eq!(read_common(&bench)["problems"], json!([]));
    // Ben's own is still his, a variant of his own on the new common, and differs from common's.
    assert_eq!(listed(BEN, EVENING), [row("why", "mine", "changed")]);
}

fn read_common(bench: &Bench) -> Value {
    call(bench, PERSON, Command::ReadText, json!({ "name": "why" }))
}

#[test]
fn a_text_is_named_plainly_and_read_only_where_it_is() {
    let (bench, _) = worked_on("text-names");
    let refused = |command: Command, ask: Value| bench.call(PERSON, command, &ask).unwrap_err();
    let badly = json!({ "variant": EVENING, "name": "../outside", "markdown": "x" });
    assert!(matches!(
        refused(Command::WriteText, badly),
        Error::Invalid(_)
    ));
    let nowhere = json!({ "variant": "nowhere", "name": "why", "markdown": "x" });
    assert!(matches!(
        refused(Command::WriteText, nowhere),
        Error::NotFound(_)
    ));
    let missing = json!({ "variant": EVENING, "name": "why" });
    assert!(matches!(
        refused(Command::ReadText, missing),
        Error::NotFound(_)
    ));
}
