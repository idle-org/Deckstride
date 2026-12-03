//! Independent presentation host IPC and process-owned sleep protection.
use crate::{
    document::FrameInfo,
    worker::{read_json, spawn_mode, write_json},
};
use serde::{Deserialize, Serialize};
use std::{
    io::Read,
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, SyncSender},
    },
    time::{Duration, Instant},
};
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub enum DisplayAction {
    Swap,
    Keep,
    Revert,
}
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub struct HostState {
    #[serde(default)]
    pub zoom: crate::zoom::Sync,
    #[serde(default)]
    pub zoom_only: bool,
    #[serde(default)]
    pub overlay: crate::tools::Overlay,
    #[serde(default)]
    pub overlay_only: bool,
    #[serde(default)]
    pub slide_colors: crate::settings::SlideColors,
    #[serde(default)]
    pub setup_controls: bool,
    #[serde(default)]
    pub route_trial: Option<u64>,
    pub sequence: u64,
    #[serde(default)]
    pub generation: u64,
    pub page: usize,
    pub frame: Option<FrameInfo>,
    pub preload: Vec<FrameInfo>,
    #[serde(default)]
    pub buffer_mib: u32,
    pub monitors: Vec<String>,
    pub fullscreen: bool,
    #[serde(default)]
    pub screen_fullscreen: std::collections::BTreeMap<String, bool>,
    pub blanked: bool,
    #[serde(default)]
    pub blank_picture: Option<FrameInfo>,
    pub quit: bool,
}
impl HostState {
    pub fn fullscreen_on(&self, monitor: &str) -> bool {
        self.screen_fullscreen
            .get(monitor)
            .copied()
            .unwrap_or(self.fullscreen)
    }
}
/// Actual size of the reference Slides window, never Presenter content.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OutputViewport {
    pub monitor: String,
    pub size: [u32; 2],
    pub fullscreen: bool,
}
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub struct Ack {
    #[serde(default)]
    pub viewport: Option<OutputViewport>,
    #[serde(default)]
    pub zoom: Option<crate::zoom::Sync>,
    #[serde(default)]
    pub zoom_slow: bool,
    /// Explicit operator blanking, separate from diagnostic status messages.
    #[serde(default)]
    pub request_blank: bool,
    /// Previous (-1) or next (+1) slide requested from an output window's keyboard;
    /// 0 when none. Only the sign is used.
    #[serde(default)]
    pub request_navigate: i32,
    #[serde(default)]
    pub request_quit: bool,
    #[serde(default)]
    pub display_action: Option<DisplayAction>,
    #[serde(default)]
    pub route_trial: Option<u64>,
    pub sequence: u64,
    pub page: Option<usize>,
    pub status: String,
    pub awake: String,
    #[serde(default)]
    pub generation: u64,
    #[serde(default)]
    pub buffered: usize,
}
/// Lightweight crop/annotation updates must never discard queued frame/routing state.
pub fn coalesce(latest: &mut Option<HostState>, command: HostState) {
    if (command.zoom_only || command.overlay_only)
        && let Some(previous) = latest
    {
        if previous.generation == command.generation && previous.page == command.page {
            let previous_is_lightweight = previous.zoom_only || previous.overlay_only;
            if command.zoom_only {
                previous.zoom.accept_presenter(command.zoom);
                previous.zoom_only |= previous_is_lightweight;
            }
            if command.overlay_only {
                previous.overlay = command.overlay.normalized();
                previous.overlay_only |= previous_is_lightweight;
            }
        }
    } else {
        *latest = Some(command);
    }
}
pub struct OutputLink {
    pub tx: SyncSender<HostState>,
    pub rx: Receiver<Ack>,
    stop: Arc<AtomicBool>,
    manager: Option<std::thread::JoinHandle<()>>,
    child: Arc<Mutex<Option<Child>>>,
}
impl Default for OutputLink {
    fn default() -> Self {
        Self::new()
    }
}
impl OutputLink {
    pub fn new() -> Self {
        Self::with_program(std::env::current_exe().unwrap_or_default())
    }
    pub fn with_program(program: PathBuf) -> Self {
        let (tx, commands) = mpsc::sync_channel::<HostState>(2);
        let (results, rx) = mpsc::sync_channel(8);
        let stop = Arc::new(AtomicBool::new(false));
        let end = stop.clone();
        let child = Arc::new(Mutex::new(None));
        let managed_child = child.clone();
        let manager = std::thread::spawn(move || {
            let mut attempts = 0;
            while !end.load(Ordering::Relaxed) && attempts < 3 {
                attempts += 1;
                let mut command = Command::new(&program);
                command
                    .arg("--presentation-host")
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .stderr(Stdio::null());
                crate::worker::quiet_child(&mut command);
                let mut process = match command.spawn() {
                    Ok(c) => c,
                    Err(e) => {
                        let _ = results.try_send(Ack {
                            status: e.to_string(),
                            ..Default::default()
                        });
                        return;
                    }
                };
                let mut stdin = process.stdin.take().unwrap();
                let mut stdout = process.stdout.take().unwrap();
                *managed_child.lock().unwrap() = Some(process);
                let (ack_tx, ack_rx) = mpsc::sync_channel(8);
                std::thread::spawn(move || {
                    while let Ok(ack) = read_json::<Ack>(&mut stdout) {
                        let _ = ack_tx.try_send(ack);
                    }
                });
                let mut heartbeat = Instant::now();
                let mut last: Option<HostState> = None;
                loop {
                    if end.load(Ordering::Relaxed) {
                        let _ = write_json(
                            &mut stdin,
                            &HostState {
                                quit: true,
                                ..Default::default()
                            },
                        );
                        std::thread::sleep(Duration::from_millis(300));
                        terminate_output(&managed_child);
                        return;
                    }
                    let mut latest = None;
                    while let Ok(command) = commands.try_recv() {
                        coalesce(&mut latest, command);
                    }
                    if let Some(command) = latest {
                        if write_json(&mut stdin, &command).is_err() {
                            break;
                        }
                        last = Some(command);
                    }
                    while let Ok(ack) = ack_rx.try_recv() {
                        heartbeat = Instant::now();
                        let _ = results.try_send(ack);
                    }
                    if managed_child
                        .lock()
                        .unwrap()
                        .as_mut()
                        .is_none_or(|c| c.try_wait().ok().flatten().is_some())
                        || heartbeat.elapsed() > Duration::from_secs(8)
                    {
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(4));
                }
                terminate_output(&managed_child);
                let _ = results.try_send(Ack {
                    status:
                        "Slides process stopped. Restarting with the current output visibility."
                            .into(),
                    ..Default::default()
                });
                // Restart receives fresh routes, frame and visibility from the presenter.
                drop(last);
                std::thread::sleep(Duration::from_millis(250));
            }
        });
        Self {
            tx,
            rx,
            stop,
            manager: Some(manager),
            child,
        }
    }
}
impl OutputLink {
    /// Called after the event loop exits, never from an input/render callback.
    pub fn shutdown(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        let grace = Instant::now() + Duration::from_millis(500);
        while self.manager.as_ref().is_some_and(|t| !t.is_finished()) && Instant::now() < grace {
            std::thread::sleep(Duration::from_millis(10));
        }
        // This does not use the IPC writer: it also works when that writer is blocked.
        terminate_output(&self.child);
        let deadline = Instant::now() + Duration::from_secs(1);
        while self.manager.as_ref().is_some_and(|t| !t.is_finished()) && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(10));
        }
        if self
            .manager
            .as_ref()
            .is_some_and(std::thread::JoinHandle::is_finished)
            && let Some(t) = self.manager.take()
        {
            let _ = t.join();
        }
    }
}
fn terminate_output(child: &Mutex<Option<Child>>) {
    if let Some(mut process) = child.lock().unwrap().take() {
        let _ = process.kill();
        let _ = process.wait();
    }
}
impl Drop for OutputLink {
    fn drop(&mut self) {
        self.shutdown();
    }
}

pub struct SleepLease {
    child: Option<Child>,
    pub status: Receiver<String>,
}
impl Default for SleepLease {
    fn default() -> Self {
        Self::new()
    }
}
impl SleepLease {
    pub fn new() -> Self {
        let (tx, status) = mpsc::sync_channel(1);
        let child = match spawn_mode("--keep-awake") {
            Ok(mut child) => {
                let mut stdout = child.stdout.take().unwrap();
                std::thread::spawn(move || {
                    let result = read_json::<String>(&mut stdout)
                        .unwrap_or_else(|e| format!("Sleep protection unavailable: {e}"));
                    let _ = tx.try_send(result);
                });
                Some(child)
            }
            Err(e) => {
                let _ = tx.try_send(format!("Sleep protection unavailable: {e}"));
                None
            }
        };
        Self { child, status }
    }
}
impl Drop for SleepLease {
    fn drop(&mut self) {
        if let Some(child) = &mut self.child {
            drop(child.stdin.take());
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}
pub fn keep_awake() -> Result<(), String> {
    #[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
    let guard = keepawake::Builder::default()
        .display(true)
        .idle(true)
        .reason("Deckstride presentation")
        .app_name("Deckstride")
        .app_reverse_domain("com.beffroi.deckstride")
        .create();
    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    let guard: Result<(), String> = Err(format!(
        "No native sleep-inhibition backend for {}",
        std::env::consts::OS
    ));
    #[cfg(target_os = "linux")]
    let x11 = X11Lease::new();
    let status = match &guard {
        // A named binding: the guard is `()` where no native backend exists.
        Ok(_held) => "Display/system idle inhibition active".to_owned(),
        Err(e) => {
            #[cfg(target_os = "linux")]
            if x11.is_some() {
                return hold_x11_fallback(
                    x11,
                    format!("X11 display/DPMS protected; system sleep unavailable: {e}"),
                );
            }
            format!("Sleep protection unavailable: {e}")
        }
    };
    write_json(&mut std::io::stdout().lock(), &status)?;
    // Holding the guard in this process ties every OS lease to its pipe/lifetime.
    let mut byte = [0];
    let _ = std::io::stdin().read(&mut byte);
    drop(guard);
    Ok(())
}

#[cfg(target_os = "linux")]
struct X11Lease {
    lib: x11_dl::xlib::Xlib,
    xss: x11_dl::xss::Xss,
    display: *mut x11_dl::xlib::Display,
}
#[cfg(target_os = "linux")]
impl X11Lease {
    fn new() -> Option<Self> {
        if std::env::var_os("WAYLAND_DISPLAY").is_some() {
            return None;
        }
        let lib = x11_dl::xlib::Xlib::open().ok()?;
        let xss = x11_dl::xss::Xss::open().ok()?;
        // This helper process is single-threaded; the connection and extension outlive calls.
        let display = unsafe { (lib.XOpenDisplay)(std::ptr::null()) };
        if display.is_null() {
            return None;
        }
        let (mut major, mut minor) = (0, 0);
        let available =
            unsafe { (xss.XScreenSaverQueryVersion)(display, &raw mut major, &raw mut minor) };
        if available == 0 || (major, minor) < (1, 1) {
            unsafe {
                (lib.XCloseDisplay)(display);
            }
            return None;
        }
        unsafe {
            (xss.XScreenSaverSuspend)(display, 1);
            (lib.XFlush)(display);
        }
        Some(Self { lib, xss, display })
    }
}
#[cfg(target_os = "linux")]
impl Drop for X11Lease {
    fn drop(&mut self) {
        unsafe {
            (self.xss.XScreenSaverSuspend)(self.display, 0);
            (self.lib.XCloseDisplay)(self.display);
        }
    }
}
#[cfg(target_os = "linux")]
fn hold_x11_fallback(_lease: Option<X11Lease>, status: String) -> Result<(), String> {
    write_json(&mut std::io::stdout().lock(), &status)?;
    let _ = std::io::stdin().read(&mut [0]);
    Ok(())
}

#[cfg(all(test, unix))]
mod shutdown_tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    /// Start an output link on `program` and return it with its child PID.
    ///
    /// A script written just before it is executed can fail with `ETXTBSY` while a
    /// parallel test's fork still holds the write descriptor, so that error is retried.
    /// Any other spawn error fails the test with the operating system's message.
    fn spawned(program: &std::path::Path) -> (OutputLink, u32) {
        let busy = format!("os error {}", libc::ETXTBSY);
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let link = OutputLink::with_program(program.to_owned());
            loop {
                let pid = link.child.lock().unwrap().as_ref().map(Child::id);
                if let Some(pid) = pid {
                    return (link, pid);
                }
                if let Ok(ack) = link.rx.try_recv() {
                    assert!(
                        ack.status.contains(&busy) && Instant::now() < deadline,
                        "output did not spawn: {}",
                        ack.status
                    );
                    break;
                }
                assert!(Instant::now() < deadline, "output did not spawn in time");
                std::thread::sleep(Duration::from_millis(10));
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    #[test]
    fn shutdown_and_drop_reap_output_even_when_its_input_pipe_is_full() {
        // Beside the test binary rather than in the system temporary directory, which
        // some CI agents (e.g. FreeBSD) mount without execute permission.
        let scratch = std::env::current_exe().unwrap();
        let temp = tempfile::tempdir_in(scratch.parent().unwrap()).unwrap();
        let program = temp.path().join("unresponsive-output");
        std::fs::write(&program, "#!/bin/sh\nexec sleep 60\n").unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
        for explicit in [true, false] {
            let (mut link, pid) = spawned(&program);
            let child = link.child.clone();
            link.tx
                .send(HostState {
                    monitors: vec!["x".repeat(2 * 1024 * 1024)],
                    ..Default::default()
                })
                .unwrap();
            // The child never reads stdin: this message is larger than the pipe capacity.
            std::thread::sleep(Duration::from_millis(100));
            let start = Instant::now();
            if explicit {
                link.shutdown();
                assert!(link.manager.is_none());
            }
            drop(link);
            assert!(start.elapsed() < Duration::from_secs(2));
            assert!(child.lock().unwrap().is_none());
            // The PID is only used immediately after reaping our own child.
            assert_eq!(unsafe { libc::kill(pid as i32, 0) }, -1);
        }
    }
}
