//! Opt-in local HTTP remote control for Bitfocus Companion and other show controllers.
//!
//! A listener thread answers `GET /status` from a snapshot the UI thread publishes and
//! forwards `POST /control/...` commands through a bounded channel. The UI thread
//! drains that channel in [`crate::studio::Studio::poll`] and never waits on the
//! network: it only uses `try_recv`, `try_send` and `try_lock`. HTTP threads wait at
//! most `REPLY_TIMEOUT` (two seconds) for the UI thread to answer a command.
//!
//! The feed is unauthenticated and meant for a trusted show network. It is disabled
//! by default and listens on the loopback interface unless other computers are
//! explicitly allowed. Requests carrying a browser `Origin` header are refused so
//! web pages cannot drive the show. See `docs/interfaces/remote-control.md`.
use serde::{Deserialize, Serialize};
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
        mpsc::{Receiver, SyncSender, TrySendError, sync_channel},
    },
    thread,
    time::Duration,
};

/// Default listener port; the PowerPoint video monitor uses 18080.
pub const DEFAULT_PORT: u16 = 18090;
/// Version of the `/status` and `/control` contract.
pub const API_VERSION: u32 = 1;
/// Longest an HTTP thread waits for the UI thread to apply a command.
pub const REPLY_TIMEOUT: Duration = Duration::from_secs(2);
/// Simultaneous connections; further clients are closed without a response.
const MAX_CONNECTIONS: usize = 8;
/// Commands queued for the UI thread; a full queue answers `busy`.
const QUEUE: usize = 16;
/// Commands applied per UI poll, so a flood cannot stall a frame.
pub const COMMANDS_PER_POLL: usize = 8;
/// Request line plus headers.
const MAX_HEAD: u64 = 8 * 1024;
/// How often the listener checks whether it was stopped.
const ACCEPT_POLL: Duration = Duration::from_millis(50);
/// Bind attempts while a previous listener on the same port shuts down.
const BIND_ATTEMPTS: u32 = 20;

/// Saved remote-control preferences (settings v1 `[remote_control]`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub enabled: bool,
    /// Listen on every interface instead of loopback only.
    pub allow_network: bool,
    pub port: u16,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            enabled: false,
            allow_network: false,
            port: DEFAULT_PORT,
        }
    }
}
impl Config {
    pub fn validate(&self) -> Result<(), String> {
        if self.port == 0 {
            return Err("Remote control port must be 1–65535".into());
        }
        Ok(())
    }
    fn address(&self) -> SocketAddr {
        let ip = if self.allow_network {
            IpAddr::V4(Ipv4Addr::UNSPECIFIED)
        } else {
            IpAddr::V4(Ipv4Addr::LOCALHOST)
        };
        SocketAddr::new(ip, self.port)
    }
}

/// On/off controls accept an explicit state so a button press is idempotent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Switch {
    Toggle,
    On,
    Off,
}
impl Switch {
    fn parse(text: Option<&str>) -> Option<Self> {
        match text {
            None | Some("toggle") => Some(Self::Toggle),
            Some("on") => Some(Self::On),
            Some("off") => Some(Self::Off),
            _ => None,
        }
    }
    /// The state after applying this switch to `current`.
    pub fn apply(self, current: bool) -> bool {
        match self {
            Self::Toggle => !current,
            Self::On => true,
            Self::Off => false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimerCommand {
    Toggle,
    Start,
    Pause,
    Reset,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Next,
    Previous,
    First,
    Last,
    /// One-based slide number, as shown to the operator.
    Go(usize),
    Blank(Switch),
    Timer(TimerCommand),
    Autoplay(Switch),
    ClearAnnotations,
    ResetZoom,
}
impl Command {
    /// Parse the path of `POST /control/...`.
    pub fn from_path(path: &str) -> Option<Self> {
        let rest = path.strip_prefix("/control/")?;
        let mut parts = rest.split('/');
        let (head, arg) = (parts.next()?, parts.next());
        if parts.next().is_some() {
            return None;
        }
        Some(match (head, arg) {
            ("next", None) => Self::Next,
            ("previous", None) => Self::Previous,
            ("first", None) => Self::First,
            ("last", None) => Self::Last,
            ("goto", Some(n)) => {
                // Digits only: no sign, whitespace or empty value.
                if n.is_empty() || n.len() > 6 || !n.bytes().all(|b| b.is_ascii_digit()) {
                    return None;
                }
                Self::Go(n.parse().ok().filter(|&n| n > 0)?)
            }
            ("blank", arg) => Self::Blank(Switch::parse(arg)?),
            ("autoplay", arg) => Self::Autoplay(Switch::parse(arg)?),
            ("timer", Some("toggle")) => Self::Timer(TimerCommand::Toggle),
            ("timer", Some("start")) => Self::Timer(TimerCommand::Start),
            ("timer", Some("pause")) => Self::Timer(TimerCommand::Pause),
            ("timer", Some("reset")) => Self::Timer(TimerCommand::Reset),
            ("annotations", Some("clear")) => Self::ClearAnnotations,
            ("zoom", Some("reset")) => Self::ResetZoom,
            _ => return None,
        })
    }
}

/// Why the presenter declined a command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    NotReady,
    NoDocument,
    SlideOutOfRange,
    DisplayTrial,
    Busy,
    Unavailable,
}
impl Refusal {
    pub fn code(self) -> &'static str {
        match self {
            Self::NotReady => "not_ready",
            Self::NoDocument => "no_document",
            Self::SlideOutOfRange => "slide_out_of_range",
            Self::DisplayTrial => "display_trial",
            Self::Busy => "busy",
            Self::Unavailable => "deckstride_unavailable",
        }
    }
    fn http(self) -> &'static str {
        match self {
            Self::SlideOutOfRange => "422 Unprocessable Entity",
            Self::NoDocument | Self::DisplayTrial | Self::NotReady => "409 Conflict",
            Self::Busy | Self::Unavailable => "503 Service Unavailable",
        }
    }
}

/// One command waiting for the UI thread; reply with `try_send`.
pub struct Request {
    pub command: Command,
    pub reply: SyncSender<Result<(), Refusal>>,
}

/// `GET /status` body: a snapshot of the operator's show, without paths or notes.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub api: u32,
    pub app_version: String,
    pub ready: bool,
    pub loading: bool,
    pub document_loaded: bool,
    /// File or folder name only, never the full path.
    pub document_name: String,
    /// One-based current slide, or 0 without a document.
    pub current_slide: usize,
    pub total_slides: usize,
    /// One-based slide confirmed on the audience output, if any.
    pub displayed_slide: Option<usize>,
    pub blanked: bool,
    /// Configured audience (Slides) screens.
    pub outputs: usize,
    pub display_trial: bool,
    pub timer_mode: &'static str,
    pub timer_running: bool,
    pub timer_waiting: bool,
    /// Elapsed seconds, or remaining seconds in countdown mode.
    pub timer_seconds: u64,
    pub timer_limit_seconds: Option<u64>,
    pub autoplay: bool,
    pub autoplay_seconds: f32,
    pub autoplay_loop: bool,
    pub zoomed: bool,
    pub annotations: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Listener {
    Starting,
    Listening(SocketAddr),
    Failed(String),
}

struct Shared {
    status: Mutex<String>,
    listener: Mutex<Listener>,
    commands: SyncSender<Request>,
    stop: AtomicBool,
    connections: AtomicUsize,
}

/// A running listener; dropping it stops the thread within 50 ms.
pub struct Server {
    shared: Arc<Shared>,
    pub config: Config,
    requests: Receiver<Request>,
    published: String,
}
impl Server {
    /// Start listening in a background thread; binding never blocks the caller.
    pub fn start(config: Config) -> Self {
        Self::start_at(config, config.address())
    }
    fn start_at(config: Config, address: SocketAddr) -> Self {
        let (commands, requests) = sync_channel(QUEUE);
        let shared = Arc::new(Shared {
            status: Mutex::new("{}".into()),
            listener: Mutex::new(Listener::Starting),
            commands,
            stop: AtomicBool::new(false),
            connections: AtomicUsize::new(0),
        });
        let thread_shared = shared.clone();
        let spawned = thread::Builder::new()
            .name("deckstride-remote".into())
            .spawn(move || listen(address, &thread_shared));
        if let Err(error) = spawned
            && let Ok(mut listener) = shared.listener.lock()
        {
            *listener = Listener::Failed(format!("Could not start the listener: {error}"));
        }
        Self {
            shared,
            config,
            requests,
            published: String::new(),
        }
    }
    /// Listener state, or `None` if a feed thread holds it right now.
    pub fn listener(&self) -> Option<Listener> {
        self.shared.listener.try_lock().ok().map(|l| l.clone())
    }
    /// Next queued command, without waiting.
    pub fn next_request(&self) -> Option<Request> {
        self.requests.try_recv().ok()
    }
    /// Publish a new status snapshot; a contended lock retries on the next poll.
    pub fn publish(&mut self, status: &Status) {
        let Ok(json) = serde_json::to_string(status) else {
            return;
        };
        if json == self.published {
            return;
        }
        if let Ok(mut shared) = self.shared.status.try_lock() {
            shared.clone_from(&json);
            self.published = json;
        }
    }
}
impl Drop for Server {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Relaxed);
    }
}

fn set_listener(shared: &Shared, state: Listener) {
    if let Ok(mut listener) = shared.listener.lock() {
        *listener = state;
    }
}

fn listen(address: SocketAddr, shared: &Arc<Shared>) {
    let mut attempt = 0;
    let listener = loop {
        match TcpListener::bind(address) {
            Ok(listener) => break listener,
            // A listener stopped a moment ago may still hold the port.
            Err(error)
                if error.kind() == std::io::ErrorKind::AddrInUse
                    && attempt + 1 < BIND_ATTEMPTS
                    && !shared.stop.load(Ordering::Relaxed) =>
            {
                attempt += 1;
                thread::sleep(Duration::from_millis(100));
            }
            Err(error) => {
                set_listener(
                    shared,
                    Listener::Failed(format!("Cannot listen on {address}: {error}")),
                );
                return;
            }
        }
    };
    if let Err(error) = listener.set_nonblocking(true) {
        set_listener(shared, Listener::Failed(error.to_string()));
        return;
    }
    set_listener(
        shared,
        Listener::Listening(listener.local_addr().unwrap_or(address)),
    );
    while !shared.stop.load(Ordering::Relaxed) {
        match listener.accept() {
            Ok((stream, _)) => {
                if shared.connections.fetch_add(1, Ordering::AcqRel) >= MAX_CONNECTIONS {
                    shared.connections.fetch_sub(1, Ordering::AcqRel);
                    continue;
                }
                let shared = shared.clone();
                let spawned = thread::Builder::new()
                    .name("deckstride-remote-client".into())
                    .spawn({
                        let shared = shared.clone();
                        move || {
                            let _ = respond(stream, &shared);
                            shared.connections.fetch_sub(1, Ordering::AcqRel);
                        }
                    });
                if spawned.is_err() {
                    shared.connections.fetch_sub(1, Ordering::AcqRel);
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                thread::sleep(ACCEPT_POLL);
            }
            Err(_) => thread::sleep(ACCEPT_POLL),
        }
    }
}

/// Parsed request head: method, path without query, and whether a browser sent it.
struct Head {
    method: String,
    path: String,
    origin: bool,
}

fn read_head(stream: &mut TcpStream) -> std::io::Result<Head> {
    let mut reader = BufReader::new(Read::take(&mut *stream, MAX_HEAD));
    let mut line = String::new();
    reader.read_line(&mut line)?;
    let mut parts = line.split_whitespace();
    let method = parts.next().unwrap_or_default().to_owned();
    let path = parts
        .next()
        .unwrap_or_default()
        .split('?')
        .next()
        .unwrap_or_default()
        .to_owned();
    // Read the headers so closing the socket does not reset unread request bytes.
    let mut origin = false;
    loop {
        let mut header = String::new();
        if reader.read_line(&mut header)? == 0 || header.trim().is_empty() {
            break;
        }
        if let Some((name, _)) = header.split_once(':') {
            origin |= name.trim().eq_ignore_ascii_case("origin");
        }
    }
    Ok(Head {
        method,
        path,
        origin,
    })
}

fn respond(mut stream: TcpStream, shared: &Shared) -> std::io::Result<()> {
    stream.set_nonblocking(false)?;
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
    stream.set_write_timeout(Some(Duration::from_secs(2)))?;
    let head = read_head(&mut stream)?;
    let (status, body) = route(&head, shared);
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )?;
    stream.flush()
}

fn error(status: &'static str, code: &str) -> (&'static str, String) {
    (status, format!(r#"{{"error":"{code}"}}"#))
}

fn route(head: &Head, shared: &Shared) -> (&'static str, String) {
    if head.origin {
        return error("403 Forbidden", "browser_origin_refused");
    }
    let command = Command::from_path(&head.path);
    match (head.method.as_str(), head.path.as_str(), command) {
        ("GET", "/status", _) => (
            "200 OK",
            shared
                .status
                .lock()
                .map_or_else(|_| "{}".into(), |s| s.clone()),
        ),
        ("POST", _, Some(command)) => match submit(shared, command) {
            Ok(()) => ("200 OK", r#"{"ok":true}"#.into()),
            Err(refusal) => error(refusal.http(), refusal.code()),
        },
        (_, "/status", _) | (_, _, Some(_)) => {
            error("405 Method Not Allowed", "method_not_allowed")
        }
        (_, path, None) if path.starts_with("/control/") => {
            error("404 Not Found", "unknown_command")
        }
        _ => error("404 Not Found", "not_found"),
    }
}

fn submit(shared: &Shared, command: Command) -> Result<(), Refusal> {
    let (reply, answer) = sync_channel(1);
    match shared.commands.try_send(Request { command, reply }) {
        Ok(()) => {}
        Err(TrySendError::Full(_)) => return Err(Refusal::Busy),
        Err(TrySendError::Disconnected(_)) => return Err(Refusal::Unavailable),
    }
    answer
        .recv_timeout(REPLY_TIMEOUT)
        .unwrap_or(Err(Refusal::Unavailable))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    #[test]
    fn control_paths_parse_strictly() {
        for (path, command) in [
            ("/control/next", Command::Next),
            ("/control/previous", Command::Previous),
            ("/control/first", Command::First),
            ("/control/last", Command::Last),
            ("/control/goto/12", Command::Go(12)),
            ("/control/blank", Command::Blank(Switch::Toggle)),
            ("/control/blank/toggle", Command::Blank(Switch::Toggle)),
            ("/control/blank/on", Command::Blank(Switch::On)),
            ("/control/blank/off", Command::Blank(Switch::Off)),
            ("/control/autoplay/on", Command::Autoplay(Switch::On)),
            (
                "/control/timer/toggle",
                Command::Timer(TimerCommand::Toggle),
            ),
            ("/control/timer/start", Command::Timer(TimerCommand::Start)),
            ("/control/timer/pause", Command::Timer(TimerCommand::Pause)),
            ("/control/timer/reset", Command::Timer(TimerCommand::Reset)),
            ("/control/annotations/clear", Command::ClearAnnotations),
            ("/control/zoom/reset", Command::ResetZoom),
        ] {
            assert_eq!(Command::from_path(path), Some(command), "{path}");
        }
        for path in [
            "/control/goto/0",
            "/control/goto/",
            "/control/goto/-1",
            "/control/goto/+2",
            "/control/goto/1234567",
            "/control/goto",
            "/control/next/1",
            "/control/blank/maybe",
            "/control/timer",
            "/control/zoom",
            "/control/",
            "/control/next/",
            "/status",
        ] {
            assert_eq!(Command::from_path(path), None, "{path}");
        }
        assert!(Switch::Toggle.apply(false) && !Switch::Toggle.apply(true));
        assert!(Switch::On.apply(true) && !Switch::Off.apply(true));
        assert!(Config::default().validate().is_ok());
        assert!(
            Config {
                port: 0,
                ..Config::default()
            }
            .validate()
            .is_err()
        );
    }

    #[test]
    fn status_fields_match_the_documented_example() {
        let example: serde_json::Value = serde_json::from_str(include_str!(
            "../../../docs/interfaces/examples/remote-status-v1.json"
        ))
        .unwrap();
        let status = serde_json::to_value(Status {
            api: API_VERSION,
            timer_mode: "elapsed",
            ..Status::default()
        })
        .unwrap();
        let keys = |value: &serde_json::Value| {
            let mut keys: Vec<_> = value.as_object().unwrap().keys().cloned().collect();
            keys.sort();
            keys
        };
        assert_eq!(keys(&status), keys(&example));
        assert_eq!(example["api"], API_VERSION);
    }

    fn request(address: SocketAddr, head: &str) -> String {
        let mut client = TcpStream::connect(address).unwrap();
        write!(client, "{head}\r\nHost: localhost\r\n\r\n").unwrap();
        let mut response = String::new();
        client.read_to_string(&mut response).unwrap();
        response
    }

    fn wait_listening(server: &Server) -> SocketAddr {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            match server.listener() {
                Some(Listener::Listening(address)) => return address,
                Some(Listener::Failed(error)) => panic!("{error}"),
                _ if Instant::now() > deadline => panic!("listener did not start"),
                _ => thread::sleep(Duration::from_millis(10)),
            }
        }
    }

    #[test]
    fn serves_status_forwards_commands_and_refuses_browsers() {
        let config = Config {
            enabled: true,
            allow_network: false,
            port: 1,
        };
        let mut server = Server::start_at(config, "127.0.0.1:0".parse().unwrap());
        let address = wait_listening(&server);
        server.publish(&Status {
            api: API_VERSION,
            current_slide: 3,
            total_slides: 9,
            ..Status::default()
        });
        let status = request(address, "GET /status?x=1 HTTP/1.1");
        assert!(status.starts_with("HTTP/1.1 200 OK"), "{status}");
        assert!(status.contains(r#""currentSlide":3"#));
        assert!(status.contains(r#""totalSlides":9"#));
        assert!(!status.contains("Access-Control-Allow-Origin"));

        assert!(request(address, "GET /control/next HTTP/1.1").starts_with("HTTP/1.1 405"));
        assert!(request(address, "POST /status HTTP/1.1").starts_with("HTTP/1.1 405"));
        assert!(request(address, "GET /other HTTP/1.1").starts_with("HTTP/1.1 404"));
        let unknown = request(address, "POST /control/explode HTTP/1.1");
        assert!(unknown.contains("unknown_command"), "{unknown}");
        let browser = request(
            address,
            "POST /control/next HTTP/1.1\r\nOrigin: https://example.com",
        );
        assert!(browser.starts_with("HTTP/1.1 403"), "{browser}");
        assert!(server.next_request().is_none(), "browser command forwarded");

        // A UI loop answers through the reply channel without blocking.
        let accepted = thread::scope(|scope| {
            let client = scope.spawn(|| request(address, "POST /control/goto/4 HTTP/1.1"));
            let deadline = Instant::now() + Duration::from_secs(5);
            let request = loop {
                if let Some(request) = server.next_request() {
                    break request;
                }
                assert!(Instant::now() < deadline, "command not forwarded");
                thread::sleep(Duration::from_millis(5));
            };
            assert_eq!(request.command, Command::Go(4));
            request.reply.try_send(Ok(())).unwrap();
            client.join().unwrap()
        });
        assert!(accepted.starts_with("HTTP/1.1 200"), "{accepted}");
        assert!(accepted.contains(r#"{"ok":true}"#));

        let refused = thread::scope(|scope| {
            let client = scope.spawn(|| request(address, "POST /control/goto/99 HTTP/1.1"));
            let request = loop {
                if let Some(request) = server.next_request() {
                    break request;
                }
                thread::sleep(Duration::from_millis(5));
            };
            request
                .reply
                .try_send(Err(Refusal::SlideOutOfRange))
                .unwrap();
            client.join().unwrap()
        });
        assert!(refused.starts_with("HTTP/1.1 422"), "{refused}");
        assert!(refused.contains("slide_out_of_range"));

        // An unresponsive UI thread is reported, not waited on forever.
        let started = Instant::now();
        let timeout = request(address, "POST /control/next HTTP/1.1");
        assert!(timeout.starts_with("HTTP/1.1 503"), "{timeout}");
        assert!(timeout.contains("deckstride_unavailable"));
        assert!(started.elapsed() < REPLY_TIMEOUT + Duration::from_secs(2));
        assert!(
            server.next_request().is_some(),
            "stale command still queued"
        );

        // Dropping the server stops the listener and frees the port.
        drop(server);
        let deadline = Instant::now() + Duration::from_secs(5);
        while TcpListener::bind(address).is_err() {
            assert!(Instant::now() < deadline, "port not released");
            thread::sleep(Duration::from_millis(20));
        }
    }

    #[test]
    fn a_taken_port_is_reported() {
        let taken = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = taken.local_addr().unwrap();
        let server = Server::start_at(Config::default(), address);
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            match server.listener() {
                Some(Listener::Failed(error)) => {
                    assert!(error.contains(&address.to_string()), "{error}");
                    break;
                }
                _ if Instant::now() > deadline => panic!("failure not reported"),
                _ => thread::sleep(Duration::from_millis(20)),
            }
        }
        // Network access listens on every interface; loopback otherwise.
        assert!(
            Config {
                allow_network: true,
                ..Config::default()
            }
            .address()
            .ip()
            .is_unspecified()
        );
        assert!(Config::default().address().ip().is_loopback());
    }
}
