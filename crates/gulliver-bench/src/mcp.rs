//! The agent's face (DESIGN.md §7): the command table served over MCP, on standard input and
//! output, for one person. A tool is a [`Command`] and nothing else, and each tool's schema is
//! the schema of that command's arguments.
//!
//! An agent is offered every command that stays within the open project ([`Reach::Project`]),
//! and none that reaches further. What it may write, and where, is the commands' own rule: a
//! file is written only inside the person's changes, whoever asks and by whatever way in.
//!
//! The protocol is the `rmcp` library's to speak. What is here is the bench's part: which tools
//! there are, how one is answered, and what an agent is told when it connects.

use bench_core::{Bench, Command, Error, Reach};
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, Implementation,
    ListToolsResult, PaginatedRequestParams, ServerCapabilities, ServerConfig, Tool,
};
use rmcp::service::{RequestContext, RoleServer};
use rmcp::{ErrorData, ServerHandler, ServiceExt};
use serde_json::{Value, json};
use std::fmt::Write;
use std::sync::Arc;

/// The most the briefing says of the schemas' class names. Past it, `digest` is pointed at.
const NAMES_AT_MOST: usize = 1500;

/// What an agent's every request is answered from.
struct Agent {
    /// The open project.
    bench: Arc<Bench>,
    /// Who the agent is asking for, in every call.
    person: Arc<str>,
    /// What the agent is told when it connects.
    briefing: String,
}

/// Returns the entries of a list in one of the bench's answers.
fn entries<'a>(answer: &'a Value, list: &str) -> impl Iterator<Item = &'a Value> {
    answer[list].as_array().into_iter().flatten()
}

/// Writes what an agent is told when it connects: whom it acts for and within what limits, what
/// is on the library, the skills there are, and the names of every schema's classes.
///
/// # Errors
///
/// What stops the bench answering: the project's files cannot be read.
fn briefing(bench: &Bench, person: &str) -> Result<String, Error> {
    let ask = |command: Command, takes: Value| bench.call(person, command, &takes);
    let project = ask(Command::Project, Value::Null)?;
    let mut said = format!(
        "Gulliver Bench, open on the project \"{}\". You act for {person}.\n\
         - Read anything in the project: `library`, `contents`, `view`, `thing`, `find`, \
         `query`, `check`, `compare`, `texts`, `saved-views`, `read-file`.\n\
         - Write only {person}'s own changes: `change`, `write-text`, `save-view`, and `write-file` inside \
         `changes/{person}/<variant>/`. Anywhere else is refused. Every write is answered with \
         the variant's check: read it.\n\
         - `new-variant`, `share`, `compact` and `adopt` are {person}'s decisions: do them when \
         asked.\n\
         Read the skill `working-in-a-variant` first.\n\nSkills (`skill` gives one):\n",
        project["title"].as_str().unwrap_or_default()
    );
    for skill in entries(&ask(Command::Skill, Value::Null)?, "topics") {
        let word = |key: &str| skill[key].as_str().unwrap_or_default();
        let _ = writeln!(said, "- {}: {}", word("name"), word("about"));
    }
    said.push_str("\nThe library:\n");
    let library = ask(Command::Library, Value::Null)?;
    let mut names = String::new();
    for id in entries(&library, "ids") {
        let target = id["target"].as_str().unwrap_or_default();
        let schemas: Vec<&str> = entries(id, "schemas").filter_map(Value::as_str).collect();
        match schemas.as_slice() {
            [] => {
                let _ = writeln!(said, "- {target}");
                let briefly = json!({ "target": target, "detail": "names" });
                let digest = ask(Command::Digest, briefly)?;
                names.push_str(digest["markdown"].as_str().unwrap_or_default());
            }
            schemas => {
                let _ = writeln!(said, "- {target}, written in {}", schemas.join(", "));
            }
        }
    }
    if names.len() <= NAMES_AT_MOST {
        let _ = write!(said, "\n{names}");
    }
    said.push_str("\n`digest` says a schema whole: every class and property.\n");
    Ok(said)
}

/// Describes a command as a tool: its name, what it is for, and the schema of what it takes.
fn tool(command: Command) -> Tool {
    Tool::new(command.to_string(), command.about(), command.schema())
}

/// Writes the bench's answer as a tool's result. A call the bench refuses is still an answer, for
/// the agent to read and act on, marked as an error: its text is the bench's own sentence, and
/// its structured content is the refusal as every way in sends it, with its kind.
fn result(answer: Result<Value, Error>) -> CallToolResult {
    match answer {
        Ok(value) => CallToolResult::success(vec![ContentBlock::text(format!("{value:#}"))]),
        Err(problem) => {
            let mut refusal = CallToolResult::error(vec![ContentBlock::text(problem.to_string())]);
            refusal.structured_content = serde_json::to_value(problem.refused()).ok();
            refusal
        }
    }
}

impl ServerHandler for Agent {
    fn get_info(&self) -> ServerConfig {
        let bench = Implementation::new("gulliver-bench", env!("CARGO_PKG_VERSION"));
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(bench)
            .with_instructions(self.briefing.as_str())
    }

    async fn list_tools(
        &self,
        _page: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        let offered = |command: &&Command| command.reach() == Reach::Project;
        let tools = Command::ALL.iter().filter(offered);
        let tools = tools.map(|command| tool(*command));
        Ok(ListToolsResult::with_all_items(tools.collect()))
    }

    /// Runs the command a tool call names. The bench answers on a thread of its own and a call
    /// waits for it, so the wait is kept off the threads that serve requests.
    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let (bench, person) = (self.bench.clone(), self.person.clone());
        let arguments = request.arguments.map_or(Value::Null, Value::Object);
        let call = move || {
            let command: Command = request.name.parse()?;
            if command.reach() == Reach::Machine {
                return Err(Error::NotAllowed(format!(
                    "`{command}` reaches beyond the open project, and is not offered to an \
                     agent. The person does it, in the window or at the command line."
                )));
            }
            bench.call(&person, command, &arguments)
        };
        let answer = tokio::task::spawn_blocking(call)
            .await
            .map_err(|stopped| ErrorData::internal_error(stopped.to_string(), None))?;
        Ok(result(answer).into())
    }
}

/// Serves the command table to an agent on standard input and output, for `person`, until the
/// agent closes its end.
///
/// # Errors
///
/// Returns what went wrong, in words for whoever started the program.
pub fn serve(bench: Bench, person: &str) -> Result<(), String> {
    let briefing = briefing(&bench, person).map_err(|problem| problem.to_string())?;
    let agent = Agent {
        bench: Arc::new(bench),
        person: person.into(),
        briefing,
    };
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|e| format!("the agent's face could not start: {e}"))?;
    let served = runtime.block_on(async {
        let running = agent
            .serve(rmcp::transport::stdio())
            .await
            .map_err(|e| format!("the agent's face could not start: {e}"))?;
        running
            .waiting()
            .await
            .map_err(|e| format!("the agent's face stopped: {e}"))
    });
    // Tokio cannot stop a read of standard input that is still waiting, so the runtime is not
    // waited for.
    runtime.shutdown_background();
    served.map(|_| ())
}
