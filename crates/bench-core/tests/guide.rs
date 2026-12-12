//! The guide, read through whole (DESIGN.md §12, B8): it speaks of the program as it is, every
//! topic it points at is one, and every call it shows is one the bench would take.

use bench_core::{Command, guide, skills};
use regex::Regex;
use serde_json::Value;
use std::collections::BTreeSet;
use std::str::FromStr;

/// What a topic's file says it is called: the `title:` among its first lines.
fn title(text: &str) -> &str {
    let line = text.lines().find_map(|line| line.strip_prefix("title: "));
    line.expect("a topic says what it is called")
}

/// Every topic and every skill, by name, with its text.
fn pages() -> impl Iterator<Item = (&'static str, &'static str)> {
    guide::TOPICS.iter().chain(skills::SKILLS).copied()
}

#[test]
fn the_guide_speaks_of_the_program_as_it_is_and_not_of_how_it_was_built() {
    let of_the_build = Regex::new(
        r"(?i)later step|steps? after|step of the build|not here yet|not offered yet|so far|for now",
    )
    .unwrap();
    for (name, text) in pages() {
        if let Some(said) = of_the_build.find(text) {
            panic!("`{name}` speaks of the build: \"{}\"", said.as_str());
        }
    }
}

#[test]
fn every_topic_the_guide_points_at_is_a_topic() {
    let titles: BTreeSet<&str> = guide::TOPICS.iter().map(|(_, text)| title(text)).collect();
    // A topic is pointed at as "see *Its title*", or as "*Its title* says", "lists" or "has".
    let pointed = Regex::new(
        r"(?:[Ss]ee \*{1,2}(?P<seen>[^*]+)\*{1,2})|(?:\*(?P<told>[^*]+)\* (?:says|lists|has)\b)",
    )
    .unwrap();
    let mut found = 0;
    for (name, text) in pages() {
        for at in pointed.captures_iter(text) {
            // A title may be written over the end of a line.
            let words = at.name("seen").or(at.name("told")).unwrap().as_str();
            let topic = words.split_whitespace().collect::<Vec<_>>().join(" ");
            assert!(
                titles.contains(topic.as_str()),
                "`{name}` points at *{topic}*, and no topic is called that"
            );
            found += 1;
        }
    }
    assert!(
        found > 20,
        "only {found} pointers were found: the pattern has gone wrong"
    );
}

#[test]
fn every_call_the_guide_shows_is_one_the_bench_would_take() {
    // `gulliver-bench call NAME '{...}'`, perhaps with `--as` before `call` and the arguments
    // over several lines.
    let shown = Regex::new(
        r"(?s)gulliver-bench(?: --as \w+)? call (?P<name>[a-z-]+)(?: '(?P<given>\{.*?\})')?",
    )
    .unwrap();
    let mut found = 0;
    for (page, text) in pages() {
        for call in shown.captures_iter(text) {
            let name = &call["name"];
            let command = Command::from_str(name).unwrap_or_else(|_| {
                panic!("`{page}` calls `{name}`, and there is no such command")
            });
            let takes = command.takes();
            let Some(given) = call.name("given") else {
                let needs = takes.iter().any(|argument| argument.needed);
                assert!(
                    !needs,
                    "`{page}` calls `{name}` with nothing, and it needs something"
                );
                continue;
            };
            let given: Value = serde_json::from_str(given.as_str())
                .unwrap_or_else(|why| panic!("`{page}` gives `{name}` what is not JSON: {why}"));
            for (argument, _) in given.as_object().expect("arguments are an object") {
                assert!(
                    takes.iter().any(|taken| taken.name == *argument),
                    "`{page}` gives `{name}` `{argument}`, which it does not take"
                );
            }
            for needed in takes.iter().filter(|argument| argument.needed) {
                assert!(
                    given.get(&needed.name).is_some(),
                    "`{page}` calls `{name}` without `{}`, which it needs",
                    needed.name
                );
            }
            found += 1;
        }
    }
    assert!(
        found > 25,
        "only {found} calls were found: the pattern has gone wrong"
    );
}

#[test]
fn the_guide_begins_with_what_the_program_is_and_how_to_get_it() {
    let names: Vec<&str> = guide::TOPICS.iter().map(|(name, _)| *name).collect();
    assert_eq!(
        names[..3],
        ["what-this-is", "installing", "opening-a-project"]
    );
}
