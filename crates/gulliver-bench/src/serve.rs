//! The window's page served to a browser on this machine. It is the
//! same page and the same command table as the window, reached over HTTP in place of Tauri's
//! bridge.
//!
//! | Request | Answer |
//! |---|---|
//! | `POST /call/{name}`, the arguments as a JSON body | `200` and the command's answer, as JSON |
//! | `POST /parts/{name}`, the same | `200` and the answer in parts, each a line of JSON, sent as the bench has it ready |
//! | `GET` of anything else | that file of the page; `/` is its `index.html` |
//!
//! A request that is turned away gets the status that says why, and `{"error": "..."}` as its
//! body. [`Refusal`] lists the reasons, and [`status_of`] gives the status of each kind of error
//! the bench has.
//!
//! The page is the one compiled into this program, which is the one the window shows, so the
//! program serves it wherever it is put. [`PAGE_SETTING`] names a folder to serve a page from
//! instead: one built since the program was.
//!
//! The server listens on the loopback address only, and answers only a request whose `Host` names
//! this machine. A call is answered only when it does not come from a page of another site: any
//! page open in the person's browser can send one here, and a call changes files. Serving people on a network, with sign-in, is the later phase (DESIGN.md §8) and
//! is not this.

use axum::body::{Body, Bytes};
use axum::extract::{Path, Request, State};
use axum::http::Uri;
use axum::http::uri::Authority;
use axum::http::{HeaderMap, HeaderName, HeaderValue, Method, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use bench_core::{Bench, Command, Error, ErrorKind, Part, Refused};
use futures_util::{StreamExt, stream};
use serde_json::Value;
use std::net::Ipv4Addr;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::utils::mime_type::MimeType;
use tokio::net::TcpListener;
use tower_http::set_header::SetResponseHeaderLayer;

/// The setting that names a folder to serve the page from, in place of the page compiled in.
const PAGE_SETTING: &str = "GULLIVER_BENCH_WEB";

/// Where the page's files come from.
#[derive(Clone)]
pub enum Page {
    /// Compiled into this program, as the window has them.
    CompiledIn(Arc<tauri::Context>),
    /// A folder of files, read as each is asked for.
    Folder(PathBuf),
}

impl Page {
    /// Returns the page to serve: the folder [`PAGE_SETTING`] names, or else the page compiled
    /// into the program, which `compiled_in` holds.
    pub fn of(compiled_in: tauri::Context) -> Page {
        match std::env::var_os(PAGE_SETTING) {
            Some(folder) => Page::Folder(PathBuf::from(folder)),
            None => Page::CompiledIn(Arc::new(compiled_in)),
        }
    }

    /// Returns one file of the page: what is in it, and what kind of thing it is.
    fn file(&self, path: &str) -> Option<(String, Vec<u8>)> {
        let said = match self {
            Page::CompiledIn(context) => context.assets().get(&path.into())?.into_owned(),
            Page::Folder(folder) => {
                std::fs::read(folder.join(path.trim_start_matches('/'))).ok()?
            }
        };
        Some((MimeType::parse(&said, path), said))
    }

    /// Checks that the page is there to serve.
    fn built(&self) -> Result<(), String> {
        let missing = match self {
            _ if self.file(INDEX).is_some() => return Ok(()),
            Page::CompiledIn(_) => "this program was built without its page".to_string(),
            Page::Folder(folder) => format!("{} has no index.html", folder.display()),
        };
        Err(format!(
            "the page is not built: {missing}. Run tools/build-web.sh, and build the program again."
        ))
    }
}

/// The file of the page that `/` is.
const INDEX: &str = "/index.html";

/// Answers a file of the page.
async fn file_of_the_page(State(page): State<Page>, uri: Uri) -> Response {
    let path = match uri.path() {
        "/" => INDEX,
        other => other,
    };
    if path.split('/').any(|part| part == "..") {
        return StatusCode::NOT_FOUND.into_response();
    }
    match page.file(path) {
        Some((kind, said)) => ([(header::CONTENT_TYPE, kind)], said).into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

/// What every request is answered from.
#[derive(Clone)]
struct Served {
    /// The open project.
    bench: Arc<Bench>,
    /// Who is asking, in every call: the person the program was started for.
    person: Arc<str>,
}

/// Why a request was turned away.
///
/// Each is answered with its [status](Refusal::status), and with its kind and its words as
/// `{"kind": "...", "error": "..."}`: what the bench's own [`Refused`] says.
#[derive(Debug, thiserror::Error)]
enum Refusal {
    /// The request's `Host` does not name this machine.
    #[error("this server answers only a request that names this machine: localhost or 127.0.0.1")]
    NotThisMachine,

    /// The request was sent by a page of another site.
    #[error("this server answers a call only from its own page, not from a page of another site")]
    AnotherSite,

    /// The body is neither empty nor JSON.
    #[error("the arguments are not JSON ({0}). Send a JSON object, or no body at all")]
    NotJson(#[from] serde_json::Error),

    /// The bench did not answer the call. Its own error says why, and what kind of failure it is.
    #[error(transparent)]
    Bench(#[from] Error),

    /// The call did not finish: the task running it was stopped, or panicked.
    #[error("the bench did not finish the call: {0}")]
    Unfinished(#[from] tokio::task::JoinError),
}

impl Refusal {
    /// Returns the HTTP status that says this.
    fn status(&self) -> StatusCode {
        match self {
            Refusal::NotThisMachine | Refusal::AnotherSite => StatusCode::FORBIDDEN,
            Refusal::NotJson(_) => StatusCode::BAD_REQUEST,
            Refusal::Bench(error) => status_of(error),
            Refusal::Unfinished(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    /// Returns what kind of failure this is, in the bench's own words for kinds.
    fn kind(&self) -> ErrorKind {
        match self {
            Refusal::NotThisMachine | Refusal::AnotherSite | Refusal::NotJson(_) => {
                ErrorKind::Invalid
            }
            Refusal::Bench(error) => error.kind(),
            Refusal::Unfinished(_) => ErrorKind::Internal,
        }
    }
}

/// Returns the HTTP status that says one of the bench's errors, by its kind.
///
/// | The bench's error | Status |
/// |---|---|
/// | no such command; what was named is not there | `404 Not Found` |
/// | the call is wrong in itself | `400 Bad Request` |
/// | the bench does not let that be done | `403 Forbidden` |
/// | the project's own files stop the call | `409 Conflict` |
/// | the bench itself failed | `500 Internal Server Error` |
fn status_of(error: &Error) -> StatusCode {
    match error {
        Error::NoSuchCommand { .. } | Error::NotFound(_) | Error::NoProject => {
            StatusCode::NOT_FOUND
        }
        Error::Invalid(_) => StatusCode::BAD_REQUEST,
        Error::NotAllowed(_) => StatusCode::FORBIDDEN,
        Error::Project(_) => StatusCode::CONFLICT,
        Error::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

impl IntoResponse for Refusal {
    fn into_response(self) -> Response {
        let body = Json(Refused {
            kind: self.kind(),
            error: self.to_string(),
        });
        (self.status(), body).into_response()
    }
}

/// Runs the command a request names, for the person the server answers for.
///
/// The bench answers on a thread of its own and a call waits for it, so the wait is kept off the
/// threads that serve requests.
async fn call(
    State(served): State<Served>,
    Path(name): Path<String>,
    body: Bytes,
) -> Result<Json<Value>, Refusal> {
    let command: Command = name.parse()?;
    let arguments = arguments(&body)?;
    let answer =
        tokio::task::spawn_blocking(move || served.bench.call(&served.person, command, &arguments))
            .await?;
    Ok(Json(answer?))
}

/// How many parts of an answer may wait to be sent before the bench waits for the browser.
const PARTS_WAITING: usize = 16;

/// Writes one part of an answer as a line of JSON.
fn line(part: &Part) -> Bytes {
    Bytes::from(format!("{}\n", serde_json::json!(part)))
}

/// Runs the command a request names, and answers in parts: each a line of JSON, sent as the
/// bench has it ready. A text comes section by section, so a large one starts to read at once.
///
/// A call the bench refuses is turned away as `call` turns it away, before anything is sent.
async fn parts(
    State(served): State<Served>,
    Path(name): Path<String>,
    body: Bytes,
) -> Result<Response, Refusal> {
    let command: Command = name.parse()?;
    let arguments = arguments(&body)?;
    let (ready, mut sent) = tokio::sync::mpsc::channel::<Result<Bytes, Error>>(PARTS_WAITING);
    tokio::task::spawn_blocking(move || {
        let answered = served
            .bench
            .call_in_parts(&served.person, command, &arguments);
        let parts: Box<dyn Iterator<Item = Result<Part, Error>>> = match answered {
            Ok(parts) => Box::new(parts),
            Err(problem) => Box::new(std::iter::once(Err(problem))),
        };
        for part in parts {
            // A browser that has gone away is not waiting for the rest.
            if ready.blocking_send(part.map(|part| line(&part))).is_err() {
                break;
            }
        }
    });
    let first = sent.recv().await.unwrap_or_else(|| Ok(Bytes::new()))?;
    let rest = stream::unfold(sent, |mut sent| async move {
        let next = sent.recv().await?;
        Some((next.map_err(std::io::Error::other), sent))
    });
    let lines = stream::once(async move { Ok(first) }).chain(rest);
    let kind = [(header::CONTENT_TYPE, "application/x-ndjson")];
    Ok((kind, Body::from_stream(lines)).into_response())
}

/// Reads a call's arguments from a request's body: JSON, or nothing at all for a command that
/// takes none.
fn arguments(body: &[u8]) -> Result<Value, Refusal> {
    if body.trim_ascii().is_empty() {
        return Ok(Value::Null);
    }
    Ok(serde_json::from_slice(body)?)
}

/// Turns away a request whose `Host` does not name this machine.
///
/// No other machine can reach the loopback address. A page from another site can, when it is open
/// in this person's browser: it asks for a host name of its own that it has pointed here. Such a
/// request names that host, and is refused.
async fn only_this_machine(request: Request, next: Next) -> Result<Response, Refusal> {
    if names_this_machine(request.headers()) {
        Ok(next.run(request).await)
    } else {
        Err(Refusal::NotThisMachine)
    }
}

/// Turns away a request that changes something and was sent by a page of another site.
///
/// A page of any site, open in this person's browser, can send a request here: the browser keeps
/// the answer from it, but the bench would have acted. Reading the page's own files is left open,
/// since that is how a link to the bench is followed.
async fn only_from_its_own_page(request: Request, next: Next) -> Result<Response, Refusal> {
    let reads = matches!(*request.method(), Method::GET | Method::HEAD);
    if reads || Sender::of(request.headers()) != Sender::AnotherSite {
        Ok(next.run(request).await)
    } else {
        Err(Refusal::AnotherSite)
    }
}

/// What a browser says of the page a request was sent from, in `Sec-Fetch-Site`.
const SEC_FETCH_SITE: HeaderName = HeaderName::from_static("sec-fetch-site");

/// Who sent a request, as far as the request says.
#[derive(Debug, PartialEq, Eq)]
enum Sender {
    /// The bench's own page, or the person themself: an address typed, or a bookmark.
    ThisPage,
    /// A page of another site.
    AnotherSite,
    /// Not a browser: nothing says where it was sent from. A program on this machine, such as
    /// `curl`, which could as well run the bench itself.
    NoPage,
}

impl Sender {
    /// Reads who sent a request from its headers.
    ///
    /// A browser of today says so itself, in `Sec-Fetch-Site`, and a page cannot change that. An
    /// older one says only where the page is from, in `Origin`, which is this server's own page
    /// when it is the place the request names in `Host`.
    fn of(headers: &HeaderMap) -> Sender {
        let said = |name: HeaderName| headers.get(name).map(|value| value.to_str().ok());
        let ours = |ours: bool| {
            if ours {
                Sender::ThisPage
            } else {
                Sender::AnotherSite
            }
        };
        match (said(SEC_FETCH_SITE), said(header::ORIGIN)) {
            (Some(site), _) => ours(matches!(site, Some("same-origin" | "none"))),
            (None, Some(origin)) => ours(origin.is_some_and(|origin| is_host(origin, headers))),
            (None, None) => Sender::NoPage,
        }
    }
}

/// Returns whether an `Origin` is the place a request's `Host` names.
fn is_host(origin: &str, headers: &HeaderMap) -> bool {
    let host = headers
        .get(header::HOST)
        .and_then(|host| host.to_str().ok());
    let place = origin.parse::<Uri>().ok();
    let place = place.as_ref().and_then(Uri::authority);
    place.is_some_and(|place| host.is_some_and(|host| place.as_str().eq_ignore_ascii_case(host)))
}

/// Returns whether a request's `Host` names this machine: `localhost` or `127.0.0.1`, on any port.
fn names_this_machine(headers: &HeaderMap) -> bool {
    headers
        .get(header::HOST)
        .and_then(|host| host.to_str().ok())
        .and_then(|host| host.parse::<Authority>().ok())
        .is_some_and(|host| matches!(host.host(), "localhost" | "127.0.0.1"))
}

/// Builds the routes: the command table under `/call/`, and the page's files everywhere else.
///
/// The browser is told to keep nothing, so a page built again is the page shown.
fn router(served: Served, page: Page) -> Router {
    let keep_nothing = SetResponseHeaderLayer::overriding(
        header::CACHE_CONTROL,
        HeaderValue::from_static("no-store"),
    );
    Router::new()
        .route("/call/{name}", post(call))
        .route("/parts/{name}", post(parts))
        .fallback_service(get(file_of_the_page).with_state(page))
        .layer(keep_nothing)
        .layer(middleware::from_fn(only_from_its_own_page))
        .layer(middleware::from_fn(only_this_machine))
        .with_state(served)
}

/// Listens on this machine's loopback address and answers requests until the program is stopped.
/// Port 0 asks the system for any port that is free; the line that says where the page is says
/// which it gave.
async fn listen(routes: Router, person: &str, port: u16) -> Result<(), String> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port))
        .await
        .map_err(|e| format!("cannot listen on port {port}: {e}"))?;
    let port = listener.local_addr().map_or(port, |at| at.port());
    eprintln!(
        "Gulliver Bench, for {person}, at http://127.0.0.1:{port}  \
         (this machine only; stop with Ctrl-C)"
    );
    axum::serve(listener, routes)
        .await
        .map_err(|e| format!("the server stopped: {e}"))
}

/// Serves `page` and the command table at `http://127.0.0.1:{port}`, for `person`, until the
/// program is stopped.
///
/// # Errors
///
/// Returns what went wrong, in words for whoever started the program: the page has not been built,
/// the port cannot be listened on, or the server stopped.
pub fn serve(bench: Bench, person: &str, port: u16, page: Page) -> Result<(), String> {
    page.built()?;
    let served = Served {
        bench: Arc::new(bench),
        person: person.into(),
    };
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|e| format!("the server could not start: {e}"))?
        .block_on(listen(router(served, page), person, port))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    /// The demo project, which these tests only read.
    const DEMO: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/corner-clinic");

    /// What the server answered.
    struct Answer {
        status: StatusCode,
        headers: HeaderMap,
        body: String,
    }

    impl Answer {
        /// Returns the body, read as JSON.
        fn json(&self) -> Value {
            serde_json::from_str(&self.body).expect("the body is JSON")
        }

        /// Returns the words of a refusal.
        fn error(&self) -> String {
            self.json()["error"]
                .as_str()
                .expect("a refusal says why")
                .to_string()
        }
    }

    /// Builds a request as a browser on this machine sends it.
    fn request(method: Method, path: &str, body: &'static str) -> Request {
        Request::builder()
            .method(method)
            .uri(path)
            .header(header::HOST, "127.0.0.1:8796")
            .body(Body::from(body))
            .expect("a request")
    }

    /// Sends one request to the routes and returns the answer.
    ///
    /// The routes are over the demo project, for `ann`, and over a page of one file,
    /// `index.html`, with a file beside the page's folder that is not the page's.
    async fn ask(request: Request) -> Answer {
        let folder = tempfile::tempdir().expect("a folder for the page");
        let page = folder.path().join("page");
        std::fs::create_dir(&page).expect("the page's folder");
        std::fs::write(page.join("index.html"), "<title>A page</title>").expect("the page");
        std::fs::write(folder.path().join("beside.txt"), "not the page's").expect("a file beside");
        let served = Served {
            bench: Arc::new(Bench::open(std::path::Path::new(DEMO)).expect("the demo opens")),
            person: "ann".into(),
        };

        let response = router(served, Page::Folder(page))
            .oneshot(request)
            .await
            .expect("an answer");
        let (head, body) = response.into_parts();
        let body = body.collect().await.expect("the whole body").to_bytes();
        Answer {
            status: head.status,
            headers: head.headers,
            body: String::from_utf8(body.to_vec()).expect("the body is text"),
        }
    }

    #[tokio::test]
    async fn a_command_answers_with_its_answer() {
        let arguments = r#"{"target": "model:@corner-clinic"}"#;
        let answer = ask(request(Method::POST, "/call/contents", arguments)).await;
        assert_eq!(answer.status, StatusCode::OK);
        assert_eq!(answer.headers[header::CONTENT_TYPE], "application/json");
        assert_eq!(answer.json()["count"], 25);
    }

    #[tokio::test]
    async fn a_command_that_takes_nothing_needs_no_body_and_is_asked_by_the_servers_person() {
        let answer = ask(request(Method::POST, "/call/project", "")).await;
        assert_eq!(answer.status, StatusCode::OK);
        assert_eq!(answer.json()["title"], "Corner Clinic");
        assert_eq!(answer.json()["person"], "ann");
    }

    #[tokio::test]
    async fn a_name_that_is_no_command_is_not_found() {
        let answer = ask(request(Method::POST, "/call/nonsense", "")).await;
        assert_eq!(answer.status, StatusCode::NOT_FOUND);
        assert!(
            answer.error().contains("no command named nonsense"),
            "{}",
            answer.body
        );
    }

    #[tokio::test]
    async fn a_command_called_wrongly_is_a_bad_request() {
        let answer = ask(request(Method::POST, "/call/contents", "{}")).await;
        assert_eq!(answer.status, StatusCode::BAD_REQUEST);
        assert!(
            answer.error().contains("missing field `target`"),
            "{}",
            answer.body
        );
        // The kind is sent beside the words, so that nothing has to read the words to know it.
        assert_eq!(answer.json()["kind"], "invalid");
    }

    #[tokio::test]
    async fn a_command_asked_about_what_is_not_there_is_not_found() {
        let nowhere = r#"{"target": "model:@nowhere"}"#;
        let answer = ask(request(Method::POST, "/call/contents", nowhere)).await;
        assert_eq!(answer.status, StatusCode::NOT_FOUND);
        assert!(
            answer.error().contains("no model named `nowhere`"),
            "{}",
            answer.body
        );

        let nobody = r#"{"target": "model:@corner-clinic", "id": "nobody"}"#;
        let answer = ask(request(Method::POST, "/call/thing", nobody)).await;
        assert_eq!(answer.status, StatusCode::NOT_FOUND);
        assert_eq!(answer.json()["kind"], "not-found");
    }

    #[test]
    fn each_kind_of_error_the_bench_has_is_said_by_its_own_status() {
        let said = |error: Error| Refusal::from(error).status();
        let words = || "why".to_string();
        let no_command = Error::NoSuchCommand { name: words() };
        assert_eq!(said(no_command), StatusCode::NOT_FOUND);
        assert_eq!(said(Error::NotFound(words())), StatusCode::NOT_FOUND);
        assert_eq!(said(Error::NoProject), StatusCode::NOT_FOUND);
        assert_eq!(Refusal::from(Error::NoProject).kind(), ErrorKind::NoProject);
        assert_eq!(said(Error::Invalid(words())), StatusCode::BAD_REQUEST);
        assert_eq!(said(Error::NotAllowed(words())), StatusCode::FORBIDDEN);
        assert_eq!(said(Error::Project(words())), StatusCode::CONFLICT);
        assert_eq!(
            said(Error::Internal(words())),
            StatusCode::INTERNAL_SERVER_ERROR
        );
    }

    #[tokio::test]
    async fn a_body_that_is_not_json_is_a_bad_request() {
        let answer = ask(request(Method::POST, "/call/contents", "target=model")).await;
        assert_eq!(answer.status, StatusCode::BAD_REQUEST);
        assert!(answer.error().contains("not JSON"), "{}", answer.body);
    }

    #[tokio::test]
    async fn a_body_too_large_to_be_arguments_is_refused() {
        let mut huge = request(Method::POST, "/call/contents", "");
        *huge.body_mut() = Body::from(vec![b' '; 3 << 20]);
        assert_eq!(ask(huge).await.status, StatusCode::PAYLOAD_TOO_LARGE);
    }

    #[tokio::test]
    async fn a_command_is_run_by_post_alone() {
        let answer = ask(request(Method::GET, "/call/project", "")).await;
        assert_eq!(answer.status, StatusCode::METHOD_NOT_ALLOWED);
    }

    #[tokio::test]
    async fn a_request_that_names_another_host_is_forbidden() {
        let mut stranger = request(Method::GET, "/", "");
        let elsewhere = HeaderValue::from_static("bench.example.org");
        stranger.headers_mut().insert(header::HOST, elsewhere);
        let answer = ask(stranger).await;
        assert_eq!(answer.status, StatusCode::FORBIDDEN);
        assert!(
            answer.error().contains("names this machine"),
            "{}",
            answer.body
        );

        let mut nameless = request(Method::POST, "/call/project", "");
        nameless.headers_mut().remove(header::HOST);
        assert_eq!(ask(nameless).await.status, StatusCode::FORBIDDEN);
    }

    /// Builds a call as a browser sends it, with what the browser says of the page it is from.
    fn call_from(headers: &[(HeaderName, &'static str)]) -> Request {
        let mut call = request(Method::POST, "/call/project", "");
        for (name, value) in headers {
            let value = HeaderValue::from_static(value);
            call.headers_mut().insert(name.clone(), value);
        }
        call
    }

    #[tokio::test]
    async fn a_call_from_a_page_of_another_site_is_forbidden() {
        let strangers: [&[(HeaderName, &str)]; 4] = [
            &[(SEC_FETCH_SITE, "cross-site")],
            &[(SEC_FETCH_SITE, "same-site")],
            &[(header::ORIGIN, "https://elsewhere.example.org")],
            &[(header::ORIGIN, "null")],
        ];
        for stranger in strangers {
            let answer = ask(call_from(stranger)).await;
            assert_eq!(answer.status, StatusCode::FORBIDDEN, "{stranger:?}");
            assert!(answer.error().contains("another site"), "{}", answer.body);
        }
        // What the browser says of the page counts, whatever the page says of itself.
        let dressed = [
            (SEC_FETCH_SITE, "cross-site"),
            (header::ORIGIN, "http://127.0.0.1:8796"),
        ];
        assert_eq!(ask(call_from(&dressed)).await.status, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn a_call_from_its_own_page_or_from_no_page_is_answered() {
        let ours: [&[(HeaderName, &str)]; 4] = [
            &[],
            &[(SEC_FETCH_SITE, "same-origin")],
            &[(header::ORIGIN, "http://127.0.0.1:8796")],
            // In a codespace the page is at GitHub's address, and the browser calls it its own.
            &[
                (SEC_FETCH_SITE, "same-origin"),
                (header::ORIGIN, "https://someone-8796.app.github.dev"),
            ],
        ];
        for own in ours {
            assert_eq!(ask(call_from(own)).await.status, StatusCode::OK, "{own:?}");
        }
    }

    #[tokio::test]
    async fn the_page_is_read_by_following_a_link_from_another_site() {
        let mut followed = request(Method::GET, "/", "");
        let elsewhere = HeaderValue::from_static("cross-site");
        followed.headers_mut().insert(SEC_FETCH_SITE, elsewhere);
        assert_eq!(ask(followed).await.status, StatusCode::OK);
    }

    #[test]
    fn this_machine_is_named_as_localhost_or_the_loopback_address_on_any_port() {
        let named = |host: &'static str| {
            let mut headers = HeaderMap::new();
            headers.insert(header::HOST, HeaderValue::from_static(host));
            names_this_machine(&headers)
        };
        for host in ["localhost", "localhost:8796", "127.0.0.1", "127.0.0.1:5173"] {
            assert!(named(host), "{host} names this machine");
        }
        for host in [
            "bench.example.org",
            "localhost.example.org:8796",
            "127.0.0.1.example.org",
        ] {
            assert!(!named(host), "{host} names another");
        }
    }

    #[tokio::test]
    async fn the_page_is_served_and_the_browser_told_to_keep_nothing() {
        let answer = ask(request(Method::GET, "/", "")).await;
        assert_eq!(answer.status, StatusCode::OK);
        assert_eq!(answer.headers[header::CONTENT_TYPE], "text/html");
        assert_eq!(answer.headers[header::CACHE_CONTROL], "no-store");
        assert_eq!(answer.body, "<title>A page</title>");
    }

    #[tokio::test]
    async fn only_the_pages_own_files_are_served() {
        for path in ["/missing.js", "/../beside.txt", "/%2e%2e/beside.txt"] {
            let answer = ask(request(Method::GET, path, "")).await;
            assert_eq!(answer.status, StatusCode::NOT_FOUND, "{path}");
        }
    }
}
