//! Opt-in, visible Windows desktop guard. Never elevates, hooks, terminates,
//! suspends or changes permissions on another process. A window can appear
//! before detection. Background operations continue even while minimized.
use super::*;
use crate::window_rules::{Rules, Window, eligible, key};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::{
    ptr,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread,
};
use windows_sys::Win32::{
    Foundation::{
        CloseHandle, ERROR_ALREADY_EXISTS, FILETIME, GetLastError, HANDLE, HWND, WAIT_OBJECT_0,
    },
    Security::{GetTokenInformation, TOKEN_QUERY, TOKEN_STATISTICS, TokenStatistics},
    System::{SystemInformation::GetWindowsDirectoryW, Threading::*},
    UI::WindowsAndMessaging::*,
};
use windows_tray::{Command as TrayCommand, Tray};

struct Owned(HANDLE);
impl Drop for Owned {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}
pub struct Instance(Owned);
// Local namespace scopes this notification to the interactive session. The
// event only requests focus. It conveys no authority, paths or credentials.
pub fn instance(startup: bool) -> std::io::Result<Option<Instance>> {
    let name: Vec<u16> = "Local\\RHK-Locker-Interactive-v1\0"
        .encode_utf16()
        .collect();
    unsafe {
        let h = CreateEventW(ptr::null(), 0, 0, name.as_ptr());
        if h.is_null() {
            return Err(std::io::Error::last_os_error());
        }
        let event = Owned(h);
        if GetLastError() == ERROR_ALREADY_EXISTS {
            if !startup {
                SetEvent(h);
            }
            return Ok(None);
        }
        Ok(Some(Instance(event)))
    }
}
fn session(process: HANDLE) -> Option<(i32, u32)> {
    unsafe {
        let mut token = ptr::null_mut();
        if OpenProcessToken(process, TOKEN_QUERY, &mut token) == 0 {
            return None;
        }
        let token = Owned(token);
        let mut info = TOKEN_STATISTICS::default();
        let mut length = 0;
        if GetTokenInformation(
            token.0,
            TokenStatistics,
            (&raw mut info).cast(),
            size_of::<TOKEN_STATISTICS>() as u32,
            &mut length,
        ) == 0
        {
            return None;
        }
        Some((
            info.AuthenticationId.HighPart,
            info.AuthenticationId.LowPart,
        ))
    }
}
fn created(process: HANDLE) -> Option<u64> {
    let [mut start, mut end, mut kernel, mut user] = [FILETIME::default(); 4];
    (unsafe { GetProcessTimes(process, &mut start, &mut end, &mut kernel, &mut user) } != 0)
        .then_some((u64::from(start.dwHighDateTime) << 32) | u64::from(start.dwLowDateTime))
}
fn identify(h: HWND, login: (i32, u32), targets: &[String]) -> Option<Window> {
    unsafe {
        let mut pid = 0;
        if GetWindowThreadProcessId(h, &mut pid) == 0 || pid == std::process::id() {
            return None;
        }
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if p.is_null() {
            return None;
        }
        let p = Owned(p);
        let mut text = [0u16; 2048];
        let mut n = text.len() as u32;
        if QueryFullProcessImageNameW(p.0, 0, text.as_mut_ptr(), &mut n) == 0 {
            return None;
        }
        let path = key(&String::from_utf16(&text[..n as usize]).ok()?);
        if !targets.contains(&path) || session(p.0) != Some(login) {
            return None;
        }
        Some(Window {
            hwnd: h as isize,
            pid,
            created: created(p.0)?,
            path,
        })
    }
}
unsafe extern "system" fn enumerate(h: HWND, data: isize) -> i32 {
    // EnumWindows is synchronous. The vector lives until enumeration returns.
    unsafe {
        if IsWindowVisible(h) != 0
            && IsIconic(h) == 0
            && GetWindow(h, GW_OWNER).is_null()
            && GetWindowLongW(h, GWL_STYLE) as u32 & WS_MINIMIZEBOX != 0
        {
            (*(data as *mut Vec<HWND>)).push(h);
        }
    }
    1
}
fn raise(hwnd: isize) {
    unsafe {
        let h = hwnd as HWND;
        if IsWindowVisible(h) == 0 || IsIconic(h) != 0 {
            ShowWindowAsync(h, SW_RESTORE);
        }
        SetForegroundWindow(h);
        FlashWindow(h, 1);
    }
}
#[derive(Default)]
struct State {
    rules: Rules,
    failure: bool,
    restoring: Option<(Window, Instant)>,
}
fn scan(state: &Mutex<State>, login: (i32, u32)) -> bool {
    let targets = state.lock().unwrap().rules.targets.clone();
    if targets.is_empty() {
        return false;
    }
    let mut handles = Vec::<HWND>::new();
    if unsafe { EnumWindows(Some(enumerate), (&raw mut handles) as isize) } == 0 {
        state.lock().unwrap().failure = true;
        return false;
    }
    let visible: Vec<_> = handles
        .into_iter()
        .filter_map(|h| identify(h, login, &targets))
        .collect();
    let mut s = state.lock().unwrap();
    if s.rules.targets != targets {
        return false;
    }
    let now = Instant::now();
    let mut live = visible.clone();
    if let Some((w, t)) = &s.restoring {
        if !visible.contains(w) && t.elapsed() < Duration::from_secs(1) {
            live.push(w.clone());
        } else {
            s.restoring = None;
        }
    }
    s.rules.retain_visible(&live);
    let mut wake = false;
    if let Some((w, t)) = &s.rules.pending
        && (t.elapsed() >= Duration::from_secs(60)
            || identify(w.hwnd as HWND, login, &targets).as_ref() != Some(w))
    {
        s.rules.pending = None;
    }
    for w in visible {
        if !s.rules.needs_pin(&w, now) {
            continue;
        }
        let h = w.hwnd as HWND;
        if identify(h, login, &targets).as_ref() != Some(&w) {
            continue;
        }
        // Minimize without switching focus to an unrelated background app.
        if unsafe { ShowWindowAsync(h, SW_SHOWMINNOACTIVE) } == 0 {
            s.failure = true;
            continue;
        }
        wake |= s.rules.request(w, now);
    }
    wake
}
#[derive(Default)]
pub struct Guard {
    state: Arc<Mutex<State>>,
    stop: Arc<AtomicBool>,
    thread: Option<thread::JoinHandle<()>>,
    login: Option<(i32, u32)>,
    system: String,
    own: String,
    pub challenge: Option<Window>,
    pub quit: bool,
    pub startup: bool,
    pub open_settings: bool,
    main: isize,
    tray: Option<Tray>,
    instance: Option<Instance>,
}
impl Drop for Guard {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(t) = self.thread.take() {
            t.thread().unpark();
            let _ = t.join();
        }
    }
}
impl Guard {
    pub fn attach(&mut self, cc: &eframe::CreationContext<'_>, instance: Instance) {
        let Ok(RawWindowHandle::Win32(native)) = cc.window_handle().map(|x| x.as_raw()) else {
            return;
        };
        let hwnd = native.hwnd.get();
        self.main = hwnd;
        let event = instance.0.0 as isize;
        self.instance = Some(instance);
        let Some(login) = session(unsafe { GetCurrentProcess() }) else {
            return;
        };
        self.login = Some(login);
        self.own = std::env::current_exe()
            .ok()
            .and_then(|p| p.canonicalize().ok())
            .and_then(|p| p.to_str().map(key))
            .unwrap_or_default();
        let mut dir = [0u16; 1024];
        let n = unsafe { GetWindowsDirectoryW(dir.as_mut_ptr(), dir.len() as u32) } as usize;
        if n == 0 || n >= dir.len() {
            return;
        }
        self.system = key(&String::from_utf16_lossy(&dir[..n]));
        let stop = self.stop.clone();
        let state = self.state.clone();
        let ctx = cc.egui_ctx.clone();
        self.thread = thread::Builder::new()
            .name("KISS desktop window guard".into())
            .spawn(move || {
                while !stop.load(Ordering::Acquire) {
                    let focus = unsafe { WaitForSingleObject(event as HANDLE, 0) } == WAIT_OBJECT_0;
                    if scan(&state, login) || focus {
                        raise(hwnd);
                        ctx.request_repaint();
                    }
                    thread::park_timeout(Duration::from_millis(140));
                }
            })
            .ok()
    }
    pub fn available(&self) -> bool {
        self.thread.as_ref().is_some_and(|t| !t.is_finished())
    }
    pub fn supported(&self, path: &Path) -> bool {
        self.available()
            && path
                .to_str()
                .is_some_and(|s| eligible(&key(s), &self.system, &self.own))
    }
    pub fn sync(&mut self, apps: Option<&Launcher>) {
        if self.available() && apps.is_some_and(Launcher::window_guard) {
            if self.tray.is_none() {
                self.tray = Tray::new(self.main as HWND);
            }
        } else {
            self.tray = None;
        }
        let paths = apps
            .filter(|a| a.window_guard())
            .map(|a| {
                a.targets()
                    .iter()
                    .filter(|p| self.supported(p))
                    .map(|p| key(&p.to_string_lossy()))
                    .collect()
            })
            .unwrap_or_default();
        let mut s = self.state.lock().unwrap();
        if s.rules.targets != paths {
            s.restoring = None;
            s.failure = false;
        }
        s.rules.set(paths);
    }
    pub fn failed(&self) -> bool {
        self.state.lock().unwrap().failure
    }
    pub fn launched(&self, child: &std::process::Child, path: &Path) {
        use std::os::windows::io::AsRawHandle;
        if let Some(t) = created(child.as_raw_handle()) {
            self.state.lock().unwrap().rules.launched(
                child.id(),
                t,
                key(&path.to_string_lossy()),
                Instant::now(),
            );
        }
    }
    pub fn pending(&self) -> Option<Window> {
        self.state
            .lock()
            .unwrap()
            .rules
            .pending
            .as_ref()
            .map(|(w, _)| w.clone())
    }
    pub fn cancel(&mut self) {
        self.challenge = None;
        self.state.lock().unwrap().rules.pending = None;
    }
    pub fn approve(&mut self, w: &Window) -> bool {
        let mut s = self.state.lock().unwrap();
        let h = w.hwnd as HWND;
        if self
            .login
            .and_then(|id| identify(h, id, &s.rules.targets))
            .as_ref()
            != Some(w)
            || !s.rules.approve(w, Instant::now())
        {
            return false;
        }
        if unsafe { ShowWindowAsync(h, SW_RESTORE) } == 0 {
            s.rules.retain_visible(&[]);
            s.failure = true;
            return false;
        }
        s.restoring = Some((w.clone(), Instant::now()));
        unsafe {
            SetForegroundWindow(h);
        }
        self.challenge = None;
        true
    }
}

impl Desktop {
    fn guarding(&self) -> bool {
        self.windows.available() && self.apps.as_ref().is_some_and(Launcher::window_guard)
    }
    pub(super) fn hide_guard(&self, ctx: &Context) {
        if !self.windows.tray.as_ref().is_some_and(Tray::hide) {
            ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
        }
    }
    pub(super) fn request_exit(&mut self) {
        self.windows.cancel();
        self.windows.open_settings = false;
        self.lock();
        if self.apps.is_some() {
            self.gate = Some(Gate::Exit);
        }
    }
    pub(super) fn window_events(&mut self, ctx: &Context) {
        if self.windows.quit || self.apps.is_none() {
            return;
        }
        let close = ctx.input(|i| i.viewport().close_requested());
        if close {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            if self.guarding() {
                self.cancel_window(ctx);
            } else if self.gate == Some(Gate::Exit) {
                self.lock();
            } else {
                self.request_exit();
            }
            return;
        }
        if !self.guarding() {
            return;
        }
        let cmd = self.windows.tray.as_ref().and_then(Tray::take);
        // eframe shows its native window after the first frame. Defer hiding
        // until the next turn, unless a launch already needs a visible prompt.
        if self.windows.startup && ctx.cumulative_frame_nr() > 0 {
            self.windows.startup = false;
            if self.windows.pending().is_none() && cmd.is_none() {
                self.hide_guard(ctx);
            }
        }
        if let Some(cmd) = cmd {
            self.windows.startup = false;
            self.windows.open_settings = false;
            match cmd {
                TrayCommand::Exit => {
                    self.request_exit();
                    return;
                }
                TrayCommand::Settings => {
                    self.windows.cancel();
                    self.lock();
                    self.windows.open_settings = true;
                }
                TrayCommand::Open => {
                    if self.gate == Some(Gate::Exit) {
                        self.lock();
                    }
                }
                TrayCommand::Lock => {
                    self.windows.cancel();
                    self.lock();
                    let mut s = self.windows.state.lock().unwrap();
                    s.restoring = None;
                    s.rules.relock();
                }
            }
        }
        if self.job.is_some() {
            return;
        }
        if self.gate == Some(Gate::Exit) {
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                self.cancel_window(ctx);
            }
            return;
        }
        let pending = self.windows.pending();
        if self.windows.challenge != pending {
            self.windows.open_settings = false;
            self.lock();
            self.windows.challenge = pending;
            if self.windows.challenge.is_some() {
                ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
                ctx.send_viewport_cmd(ViewportCommand::Focus);
            }
        }
        if self.windows.challenge.is_some() && ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.cancel_window(ctx);
        }
    }
    pub(super) fn cancel_window(&mut self, ctx: &Context) {
        self.windows.open_settings = false;
        self.windows.cancel();
        self.lock();
        if self.guarding() {
            self.hide_guard(ctx);
        }
    }
    pub(super) fn window_controls(&mut self, ui: &mut Ui) {
        let active = self.guarding();
        let eligible = self
            .apps
            .as_ref()
            .is_some_and(|a| a.targets().iter().any(|p| self.windows.supported(p)));
        card(ui, |ui| {
            ui.label(heading(
                if active {
                    "Window guard on"
                } else {
                    "Windows app protection"
                },
                19.,
            ));
            if !self.windows.available() || self.windows.failed() {
                ui.colored_label(accent(ui),"Window monitoring unavailable or incomplete. Do not rely on protection outside KISS.");
            }
            ui.label(if active {"KISS minimizes supported windows and asks for your PIN. Minimize or close an unlocked app to guard it again. Close KISS to keep it running in the system tray. Exit requires your KISS PIN."}else{"Add an app, then enable the guard to request your KISS PIN when its window opens outside KISS. Until then only KISS shortcuts ask for a PIN."});
            if active && !self.windows.tray.as_ref().is_some_and(Tray::present) {
                ui.label("Tray unavailable. KISS will minimize to the taskbar.");
            }
            ui.label("Windows may briefly appear. This does not prevent execution, background work or access by an administrator.");
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add_enabled(
                        active || eligible,
                        Button::new(if active {
                            "Disable window guard"
                        } else {
                            "Enable window guard"
                        }),
                    )
                    .clicked()
                {
                    self.start(WindowGuard(!active));
                }
                if active && ui.button("Exit KISS and stop guarding").clicked() {
                    self.request_exit();
                }
            });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    #[test]
    fn exit_requires_fresh_pin_even_after_unlock_and_rejects_stale_profiles() {
        let dir = tempfile::tempdir().unwrap();
        let profile = dir.path().join("test.json");
        let mut launcher = Launcher::new("fixture pin").unwrap();
        launcher.add(&std::env::current_exe().unwrap()).unwrap();
        launcher.save(&profile, false).unwrap();
        launcher
            .set_window_guard(&profile, "fixture pin", true)
            .unwrap();
        let mut app = Desktop::new(profile.clone(), None);
        app.pass = "fixture pin".into();
        app.finish_gate().unwrap();
        assert!(app.gate.is_none());
        app.pass = "fixture pin".into();
        app.request_exit();
        assert!(app.pass.is_empty() && !app.windows.quit);
        assert_eq!(app.gate, Some(Gate::Exit));
        app.pass = "invalid".into();
        assert!(app.finish_gate().is_err());
        assert!(!app.windows.quit);
        app.cancel_window(&Context::default());
        assert_eq!(app.gate, Some(Gate::Unlock));
        assert!(app.pass.is_empty() && !app.windows.quit);
        app.request_exit();
        launcher
            .change_pin(&profile, "fixture pin", "updated pin")
            .unwrap();
        app.pass = "fixture pin".into();
        assert!(app.finish_gate().is_err());
        assert!(!app.windows.quit);
        let mut fresh = Desktop::new(profile.clone(), None);
        fresh.request_exit();
        fresh.pass = "updated pin".into();
        fresh.finish_gate().unwrap();
        assert!(fresh.windows.quit && fresh.pass.is_empty());
        assert!(Launcher::load(&profile).unwrap().window_guard());
    }

    // Run only in a disposable interactive Windows session. The fixture has
    // no data or external effects and exits on its own even if a test fails.
    #[test]
    #[ignore]
    fn fixture() {
        let label: Vec<u16> = "KISS test window\0".encode_utf16().collect();
        let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
        unsafe {
            let h = CreateWindowExW(
                0,
                class.as_ptr(),
                label.as_ptr(),
                WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                30,
                30,
                370,
                160,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null(),
            );
            assert!(!h.is_null());
            let start = Instant::now();
            let mut m = MSG::default();
            while start.elapsed() < Duration::from_secs(18) && IsWindow(h) != 0 {
                while PeekMessageW(&mut m, ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                    TranslateMessage(&m);
                    DispatchMessageW(&m);
                }
                thread::sleep(Duration::from_millis(10));
            }
        }
    }

    fn wait(mut ready: impl FnMut() -> bool) {
        for _ in 0..100 {
            if ready() {
                return;
            }
            thread::sleep(Duration::from_millis(40));
        }
        panic!("Timed out waiting for a synthetic window transition");
    }

    #[test]
    #[ignore]
    fn direct_window_requires_pin() {
        let dir = tempfile::tempdir().unwrap();
        let profile = dir.path().join("test.json");
        let exe = std::env::current_exe().unwrap();
        let mut launcher = Launcher::new("fixture pin").unwrap();
        launcher.add(&exe).unwrap();
        launcher.save(&profile, false).unwrap();
        launcher
            .set_window_guard(&profile, "fixture pin", true)
            .unwrap();
        let mut app = Desktop::new(profile, None);
        let login = session(unsafe { GetCurrentProcess() }).unwrap();
        app.windows.login = Some(login);
        // Scope the test to a **copy** of the synthetic test executable.
        let fixture = dir.path().join("sample.exe");
        std::fs::copy(&exe, &fixture).unwrap();
        let mut launcher = app.apps.take().unwrap();
        launcher.add(&fixture).unwrap();
        launcher.remove(0).unwrap();
        launcher.save(&app.profile, true).unwrap();
        app.windows
            .state
            .lock()
            .unwrap()
            .rules
            .set(vec![key(&launcher.targets()[0].to_string_lossy())]);
        app.apps = Some(launcher);
        let mut child = Command::new(&fixture)
            .args(["--ignored", "--exact", "windows_guard::tests::fixture"])
            .spawn()
            .unwrap();
        wait(|| scan(&app.windows.state, login));
        let w = app.windows.pending().unwrap();
        assert_eq!(w.pid, child.id());
        let h = w.hwnd as HWND;
        wait(|| unsafe { IsIconic(h) != 0 });
        app.windows.challenge = Some(w.clone());
        app.pass = "bad pin".into();
        assert!(app.finish_gate().is_err());
        assert!(unsafe { IsIconic(h) != 0 });
        app.windows.cancel();
        assert!(app.windows.pending().is_none());
        unsafe {
            ShowWindowAsync(h, SW_RESTORE);
        }
        wait(|| scan(&app.windows.state, login));
        wait(|| unsafe { IsIconic(h) != 0 });
        app.windows.challenge = app.windows.pending();
        thread::sleep(Duration::from_millis(300));
        app.pass = "fixture pin".into();
        app.finish_gate().unwrap();
        assert_eq!(app.gate, Some(Gate::Unlock));
        wait(|| unsafe { IsIconic(h) == 0 });
        assert!(!scan(&app.windows.state, login));
        unsafe {
            ShowWindowAsync(h, SW_MINIMIZE);
        }
        wait(|| unsafe { IsIconic(h) != 0 });
        assert!(!scan(&app.windows.state, login));
        unsafe {
            ShowWindowAsync(h, SW_RESTORE);
        }
        wait(|| scan(&app.windows.state, login));
        wait(|| unsafe { IsIconic(h) != 0 });
        unsafe {
            PostMessageW(h, WM_CLOSE, 0, 0);
        }
        assert!(child.wait().unwrap().success());
    }
}
