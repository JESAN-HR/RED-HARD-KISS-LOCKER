//! An unshown top-level window on winit's UI thread receives shell callbacks,
//! including TaskbarCreated after Explorer restarts. No injected code or hooks.
use std::{cell::Cell, ptr};
use windows_sys::{
    Win32::{
        Foundation::{ERROR_CLASS_ALREADY_EXISTS, GetLastError, HWND, POINT},
        System::LibraryLoader::GetModuleHandleW,
        UI::{Shell::*, WindowsAndMessaging::*},
    },
    core::w,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Command {
    Open,
    Lock,
    Settings,
    Exit,
}
const CALLBACK: u32 = WM_APP + 46;
const ID: usize = 1;

// One GUI and one callback window per thread. No references into Rust-owned
// window objects are exposed to reentrant callbacks or native messages.
thread_local! {
    static MAIN: Cell<HWND> = const { Cell::new(ptr::null_mut()) };
    static MESSAGE: Cell<Option<Command>> = const { Cell::new(None) };
    static PRESENT: Cell<bool> = const { Cell::new(false) };
    static RESTART: Cell<u32> = const { Cell::new(0) };
}
fn icon(hwnd: HWND, action: u32) -> bool {
    unsafe {
        let mut data = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: hwnd,
            uID: ID as u32,
            uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
            uCallbackMessage: CALLBACK,
            hIcon: LoadIconW(GetModuleHandleW(ptr::null()), ptr::without_provenance(1)),
            ..Default::default()
        };
        if data.hIcon.is_null() {
            data.hIcon = LoadIconW(ptr::null_mut(), IDI_APPLICATION);
        }
        for (dst, c) in data
            .szTip
            .iter_mut()
            .zip("KISS Locker • Window guard on".encode_utf16())
        {
            *dst = c;
        }
        Shell_NotifyIconW(action, &data) != 0
    }
}
fn popup(hwnd: HWND) -> Option<Command> {
    unsafe {
        let menu = CreatePopupMenu();
        if menu.is_null() {
            return None;
        }
        AppendMenuW(menu, MF_STRING, 1, w!("&Open KISS"));
        AppendMenuW(menu, MF_STRING, 2, w!("&Lock now"));
        AppendMenuW(menu, MF_STRING, 3, w!("&Settings"));
        AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
        AppendMenuW(menu, MF_STRING, 4, w!("E&xit KISS…"));
        SetMenuDefaultItem(menu, 1, 0);
        let mut pt = POINT::default();
        GetCursorPos(&mut pt);
        SetForegroundWindow(hwnd);
        let selected = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_NONOTIFY,
            pt.x,
            pt.y,
            0,
            hwnd,
            ptr::null(),
        );
        PostMessageW(hwnd, WM_NULL, 0, 0);
        DestroyMenu(menu);
        match selected {
            1 => Some(Command::Open),
            2 => Some(Command::Lock),
            3 => Some(Command::Settings),
            4 => Some(Command::Exit),
            _ => None,
        }
    }
}
fn show_main() {
    let h = MAIN.get();
    if !h.is_null() {
        unsafe {
            if IsWindowVisible(h) == 0 || IsIconic(h) != 0 {
                ShowWindowAsync(h, SW_RESTORE);
            }
            SetForegroundWindow(h);
            PostMessageW(h, WM_NULL, 0, 0);
        }
    }
}
unsafe extern "system" fn callback(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    if msg != 0 && msg == RESTART.get() {
        let added = icon(hwnd, NIM_ADD) || icon(hwnd, NIM_MODIFY);
        PRESENT.set(added);
        if !added {
            show_main();
        }
        return 0;
    }
    if msg == CALLBACK && wp == ID {
        let action = match lp as u32 {
            WM_LBUTTONDBLCLK | NIN_SELECT => Some(Command::Open),
            WM_RBUTTONUP | WM_CONTEXTMENU => popup(hwnd),
            _ => None,
        };
        if let Some(action) = action {
            MESSAGE.set(Some(action));
            show_main();
        }
        return 0;
    }
    if msg == WM_CLOSE {
        return 0;
    }
    unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
}

pub struct Tray(HWND);
impl Tray {
    pub fn new(main: HWND) -> Option<Self> {
        unsafe {
            let module = GetModuleHandleW(ptr::null());
            let class = WNDCLASSW {
                lpfnWndProc: Some(callback),
                hInstance: module,
                lpszClassName: w!("KISS.Guard.Tray.v1"),
                ..Default::default()
            };
            if RegisterClassW(&class) == 0 && GetLastError() != ERROR_CLASS_ALREADY_EXISTS {
                return None;
            }
            let h = CreateWindowExW(
                WS_EX_TOOLWINDOW,
                class.lpszClassName,
                w!("KISS Window Guard"),
                WS_POPUP,
                0,
                0,
                0,
                0,
                ptr::null_mut(),
                ptr::null_mut(),
                module,
                ptr::null(),
            );
            if h.is_null() {
                return None;
            }
            MAIN.set(main);
            RESTART.set(RegisterWindowMessageW(w!("TaskbarCreated")));
            PRESENT.set(icon(h, NIM_ADD));
            Some(Self(h))
        }
    }
    pub fn take(&self) -> Option<Command> {
        MESSAGE.take()
    }
    pub fn present(&self) -> bool {
        PRESENT.get()
    }
    pub fn hide(&self) -> bool {
        if !self.present() {
            return false;
        }
        unsafe { ShowWindowAsync(MAIN.get(), SW_HIDE) != 0 }
    }
}
impl Drop for Tray {
    fn drop(&mut self) {
        RESTART.set(0);
        MESSAGE.set(None);
        PRESENT.set(false);
        MAIN.set(ptr::null_mut());
        icon(self.0, NIM_DELETE);
        unsafe {
            DestroyWindow(self.0);
        }
    }
}
