//! Only window-background effects. Never change window-wide opacity or input regions.
use eframe::{
    CreationContext,
    glow::{self, HasContext},
};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Default)]
pub struct Capabilities {
    pub alpha: bool,
    pub blur: bool,
}

pub struct Effects {
    backend: Backend,
    pub available: Capabilities,
    last_probe: Instant,
    active: bool,
}

enum Backend {
    Opaque,
    #[cfg(target_os = "linux")]
    X11(Box<linux::X11>),
    #[cfg(target_os = "linux")]
    Wayland(Option<Box<linux::Kwin>>),
    #[cfg(windows)]
    Windows(isize),
}

pub fn request_alpha() -> bool {
    #[cfg(target_os = "linux")]
    {
        std::env::var_os("WAYLAND_DISPLAY").is_some()
            || std::env::var_os("WAYLAND_SOCKET").is_some()
            || linux::composited()
    }
    #[cfg(windows)]
    {
        win::composited()
    }
    #[cfg(not(any(target_os = "linux", windows)))]
    {
        false
    }
}

fn has_alpha(gl: &glow::Context) -> bool {
    // SAFETY: eframe's current GL context and its default draw framebuffer are
    // live in the creation callback. These queries don't modify GL state.
    unsafe {
        if gl.version().major >= 3 {
            let attachment = if gl.version().is_embedded {
                glow::BACK
            } else {
                glow::BACK_LEFT
            };
            gl.get_framebuffer_attachment_parameter_i32(
                glow::FRAMEBUFFER,
                attachment,
                glow::FRAMEBUFFER_ATTACHMENT_ALPHA_SIZE,
            ) > 0
        } else {
            gl.get_parameter_i32(glow::ALPHA_BITS) > 0
        }
    }
}
impl Effects {
    pub fn new(cc: &CreationContext<'_>, requested: bool) -> Self {
        let backend = if requested && cc.gl.as_deref().is_some_and(has_alpha) {
            match cc.window_handle().ok().map(|w| w.as_raw()) {
                #[cfg(target_os = "linux")]
                Some(RawWindowHandle::Xlib(w)) => linux::x11(w.window as u32),
                #[cfg(target_os = "linux")]
                Some(RawWindowHandle::Xcb(w)) => linux::x11(w.window.get()),
                #[cfg(target_os = "linux")]
                Some(RawWindowHandle::Wayland(w)) => {
                    Backend::Wayland(linux::Kwin::new(cc, w).map(Box::new))
                }
                #[cfg(windows)]
                Some(RawWindowHandle::Win32(w)) => Backend::Windows(w.hwnd.get()),
                _ => Backend::Opaque,
            }
        } else {
            Backend::Opaque
        };
        let available = backend.probe();
        Self {
            backend,
            available,
            last_probe: Instant::now(),
            active: false,
        }
    }
    pub fn refresh(&mut self) {
        if self.last_probe.elapsed() >= Duration::from_secs(1) {
            self.last_probe = Instant::now();
            self.available = self.backend.probe();
        }
    }
    pub fn blur(&mut self, requested: bool) {
        let enabled = requested && self.available.blur && self.available.alpha;
        if enabled == self.active {
            return;
        }
        let ok = match &mut self.backend {
            Backend::Opaque => false,
            #[cfg(target_os = "linux")]
            Backend::X11(x) => x.blur(enabled).is_some(),
            #[cfg(target_os = "linux")]
            Backend::Wayland(kwin) => kwin.as_mut().is_some_and(|k| k.blur(enabled)),
            #[cfg(windows)]
            Backend::Windows(hwnd) => win::set(*hwnd, enabled),
        };
        if ok {
            self.active = enabled
        } else {
            self.available.blur = false
        }
    }
}
impl Backend {
    fn probe(&self) -> Capabilities {
        match self {
            Self::Opaque => Capabilities::default(),
            #[cfg(target_os = "linux")]
            Self::X11(x) => x.probe().unwrap_or_default(),
            #[cfg(target_os = "linux")]
            Self::Wayland(k) => Capabilities {
                alpha: true,
                blur: k.is_some(),
            },
            #[cfg(windows)]
            Self::Windows(hwnd) => win::probe(*hwnd),
        }
    }
}

#[cfg(windows)]
mod win {
    use super::Capabilities;
    use windows::Win32::{Foundation::HWND, Graphics::Dwm::*};
    pub fn composited() -> bool {
        // SAFETY: DWM returns a BOOL by value and requires no input pointers.
        unsafe { DwmIsCompositionEnabled().is_ok_and(|v| v.as_bool()) }
    }
    pub fn probe(hwnd: isize) -> Capabilities {
        let mut value = DWMSBT_NONE;
        // SAFETY: the HWND belongs to the live root window. The output buffer
        // is exactly one DWM_SYSTEMBACKDROP_TYPE and lives through the call.
        let blur = unsafe {
            DwmGetWindowAttribute(
                HWND(hwnd as _),
                DWMWA_SYSTEMBACKDROP_TYPE,
                (&raw mut value).cast(),
                std::mem::size_of_val(&value) as u32,
            )
            .is_ok()
        };
        Capabilities {
            alpha: composited(),
            blur,
        }
    }
    pub fn set(hwnd: isize, enabled: bool) -> bool {
        let value = if enabled {
            DWMSBT_TRANSIENTWINDOW
        } else {
            DWMSBT_NONE
        };
        // SAFETY: window and typed buffer are live for this synchronous DWM call.
        unsafe {
            DwmSetWindowAttribute(
                HWND(hwnd as _),
                DWMWA_SYSTEMBACKDROP_TYPE,
                (&raw const value).cast(),
                std::mem::size_of_val(&value) as u32,
            )
            .is_ok()
        }
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use super::{Backend, Capabilities};
    use eframe::CreationContext;
    use raw_window_handle::{HasDisplayHandle, RawDisplayHandle, WaylandWindowHandle};
    use wayland_client::{
        Connection, EventQueue, Proxy,
        backend::ObjectId,
        delegate_noop,
        globals::{GlobalListContents, registry_queue_init},
        protocol::{wl_registry::WlRegistry, wl_surface::WlSurface},
    };
    use wayland_protocols_plasma::blur::client::{
        org_kde_kwin_blur::OrgKdeKwinBlur as Blur,
        org_kde_kwin_blur_manager::OrgKdeKwinBlurManager as Manager,
    };
    use x11rb::{
        connection::Connection as _,
        protocol::xproto::{AtomEnum, ConnectionExt, PropMode},
        rust_connection::RustConnection,
        wrapper::ConnectionExt as _,
    };

    pub struct X11 {
        conn: RustConnection,
        window: u32,
        root: u32,
        owner: u32,
        supported: u32,
        region: u32,
    }
    fn atom(conn: &RustConnection, name: &str) -> Option<u32> {
        Some(
            conn.intern_atom(false, name.as_bytes())
                .ok()?
                .reply()
                .ok()?
                .atom,
        )
    }
    fn selection(conn: &RustConnection, screen: usize) -> Option<u32> {
        atom(conn, &format!("_NET_WM_CM_S{screen}"))
    }
    pub fn composited() -> bool {
        let Some((conn, screen)) = x11rb::connect(None).ok() else {
            return false;
        };
        conn.setup().roots[screen]
            .allowed_depths
            .iter()
            .any(|d| d.depth == 32 && !d.visuals.is_empty())
            && selection(&conn, screen).is_some_and(|a| {
                conn.get_selection_owner(a)
                    .ok()
                    .and_then(|c| c.reply().ok())
                    .is_some_and(|r| r.owner != 0)
            })
    }
    pub fn x11(window: u32) -> Backend {
        X11::new(window).map_or(Backend::Opaque, |x| Backend::X11(Box::new(x)))
    }
    impl X11 {
        fn new(window: u32) -> Option<Self> {
            let (conn, _) = x11rb::connect(None).ok()?;
            let geom = conn.get_geometry(window).ok()?.reply().ok()?;
            if geom.depth != 32 {
                return None;
            }
            let screen = conn
                .setup()
                .roots
                .iter()
                .position(|s| s.root == geom.root)?;
            Some(Self {
                window,
                root: geom.root,
                owner: selection(&conn, screen)?,
                supported: atom(&conn, "_NET_SUPPORTED")?,
                region: atom(&conn, "_KDE_NET_WM_BLUR_BEHIND_REGION")?,
                conn,
            })
        }
        pub fn probe(&self) -> Option<Capabilities> {
            let alpha = self
                .conn
                .get_selection_owner(self.owner)
                .ok()?
                .reply()
                .ok()?
                .owner
                != 0;
            let blur = alpha
                && self
                    .conn
                    .get_property(false, self.root, self.supported, AtomEnum::ATOM, 0, 4096)
                    .ok()?
                    .reply()
                    .ok()?
                    .value32()
                    .is_some_and(|mut atoms| atoms.any(|a| a == self.region));
            Some(Capabilities { alpha, blur })
        }
        pub fn blur(&self, on: bool) -> Option<()> {
            let cookie = if on {
                self.conn
                    .change_property32(
                        PropMode::REPLACE,
                        self.window,
                        self.region,
                        AtomEnum::CARDINAL,
                        &[],
                    )
                    .ok()?
            } else {
                self.conn.delete_property(self.window, self.region).ok()?
            };
            cookie.check().ok()
        }
    }

    // These objects have no events. Winit still owns and dispatches the main queue.
    struct BlurState;
    delegate_noop!(BlurState: ignore Manager);
    delegate_noop!(BlurState: ignore Blur);
    impl wayland_client::Dispatch<WlRegistry, GlobalListContents> for BlurState {
        fn event(
            _: &mut Self,
            _: &WlRegistry,
            _: <WlRegistry as Proxy>::Event,
            _: &GlobalListContents,
            _: &Connection,
            _: &wayland_client::QueueHandle<Self>,
        ) {
        }
    }
    pub struct Kwin {
        manager: Manager,
        surface: WlSurface,
        blur: Option<Blur>,
        queue: EventQueue<BlurState>,
        conn: Connection,
    }
    impl Kwin {
        pub fn new(cc: &CreationContext<'_>, window: WaylandWindowHandle) -> Option<Self> {
            let RawDisplayHandle::Wayland(display) = cc.display_handle().ok()?.as_raw() else {
                return None;
            };
            // SAFETY: eframe owns the root surface and display through on_exit.
            // Borrow them on its event thread only. Never disconnect/destroy either.
            let backend = unsafe {
                wayland_client::backend::Backend::from_foreign_display(
                    display.display.as_ptr().cast(),
                )
            };
            let conn = Connection::from_backend(backend);
            let (globals, queue) = registry_queue_init::<BlurState>(&conn).ok()?;
            let manager = globals.bind(&queue.handle(), 1..=1, ()).ok()?;
            // SAFETY: this is the same live wl_surface on the display borrowed above.
            let id = unsafe {
                ObjectId::from_ptr(WlSurface::interface(), window.surface.as_ptr().cast())
            }
            .ok()?;
            let surface = WlSurface::from_id(&conn, id).ok()?;
            Some(Self {
                manager,
                surface,
                blur: None,
                queue,
                conn,
            })
        }
        pub fn blur(&mut self, on: bool) -> bool {
            if on && self.blur.is_none() {
                let blur = self.manager.create(&self.surface, &self.queue.handle(), ());
                blur.commit();
                self.blur = Some(blur);
            } else if !on && let Some(blur) = self.blur.take() {
                self.manager.unset(&self.surface);
                blur.release();
            }
            self.conn.flush().is_ok()
        }
    }
}
