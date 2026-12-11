//! The agent's face (DESIGN.md §7): the command table served over MCP, on standard input and
//! output, for one person. A tool is a [`Command`] and nothing else, so an agent can do exactly
//! what the window can. Each tool's schema is the schema of that command's arguments.
//!
//! The protocol is the `rmcp` library's to speak. What is here is the bench's part: which tools
//! there are, and how one is answered.
//!
//! At this step every command only reads. What an agent may write, and where, comes with the
//! commands that write.

use bench_core::{Bench, Command, Error};
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, Implementation,
    ListToolsResult, PaginatedRequestParams, ServerCapabilities, ServerConfig, Tool,
};
use rmcp::service::{RequestContext, RoleServer};
use rmcp::{ErrorData, ServerHandler, ServiceExt};
use serde_json::Value;
use std::sync::Arc;

/// What an agent is told when it connects.
const INSTRUCTIONS: &str = "Gulliver Bench, open on one project for one person. Every tool is a \
                            row of the bench's command table: the same commands its window calls. \
                            Start with `project` and `library`; `guide` explains the rest.";

/// What an agent's every request is answered from.
struct Agent {
    /// The open project.
    bench: Arc<Bench>,
    /// Who the agent is asking for, in every call.
    person: Arc<str>,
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
            .with_instructions(INSTRUCTIONS)
    }

    async fn list_tools(
        &self,
        _page: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        let tools = Command::ALL.iter().map(|command| tool(*command));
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
    let agent = Agent {
        bench: Arc::new(bench),
        person: person.into(),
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
