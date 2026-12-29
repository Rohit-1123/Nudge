//! Everything that talks to Win32. Only metadata is read: a program's file name and a window's frame.
use std::{ffi::c_void, sync::mpsc::Sender, sync::OnceLock};
use windows_sys::Win32::{
    Foundation::{CloseHandle, HWND, RECT},
    Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_EXTENDED_FRAME_BOUNDS},
    Media::Audio::{PlaySoundW, SND_ASYNC, SND_FILENAME, SND_NODEFAULT},
    System::Threading::{OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION},
    UI::{
        Accessibility::{SetWinEventHook, HWINEVENTHOOK},
        Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON},
        WindowsAndMessaging::*,
    },
};

/// A window handle as a plain number, so it can cross threads.
pub type Win = isize;

#[derive(Clone, Copy, Debug)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
}

static FOREGROUND: OnceLock<Sender<Win>> = OnceLock::new();

unsafe extern "system" fn on_foreground(_: HWINEVENTHOOK, _: u32, hwnd: HWND, _: i32, _: i32, _: u32, _: u32) {
    if let (Some(tx), false) = (FOREGROUND.get(), hwnd.is_null()) {
        let _ = tx.send(hwnd as Win);
    }
}

/// Windows calls us when the foreground window changes, so there is nothing to poll.
pub fn watch_foreground(tx: Sender<Win>) {
    if FOREGROUND.set(tx).is_err() {
        return;
    }
    std::thread::spawn(|| unsafe {
        let hook = SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            std::ptr::null_mut(),
            Some(on_foreground),
            0,
            0,
            WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
        );
        if hook.is_null() {
            eprintln!("nudge: foreground hook unavailable; app blocking is off");
            return;
        }
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            DispatchMessageW(&msg);
        }
    });
}

pub fn foreground() -> Win {
    unsafe { GetForegroundWindow() as Win }
}

/// The program's file name in lower case, such as `steam.exe`.
// ponytail: Store apps report applicationframehost.exe; walk its child windows if people need to block those.
pub fn exe_name(w: Win) -> Option<String> {
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(w as HWND, &mut pid);
        if pid == 0 {
            return None;
        }
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return None;
        }
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len);
        CloseHandle(h);
        (ok != 0).then(|| {
            let path = String::from_utf16_lossy(&buf[..len as usize]);
            path.rsplit('\\').next().unwrap_or("").to_lowercase()
        })
    }
}

/// The visible frame in physical pixels, or nothing if the window is hidden or minimised.
pub fn frame(w: Win) -> Option<Rect> {
    unsafe {
        let h = w as HWND;
        if IsWindowVisible(h) == 0 || IsIconic(h) != 0 {
            return None;
        }
        let mut r: RECT = std::mem::zeroed();
        let size = std::mem::size_of::<RECT>() as u32;
        let hr = DwmGetWindowAttribute(h, DWMWA_EXTENDED_FRAME_BOUNDS as u32, &mut r as *mut _ as *mut c_void, size);
        if hr != 0 && GetWindowRect(h, &mut r) == 0 {
            return None;
        }
        let (w, h) = (r.right - r.left, r.bottom - r.top);
        (w > 0 && h > 0).then_some(Rect { x: r.left as f64, y: r.top as f64, w: w as f64 })
    }
}

/// The same request as clicking the X: the program can still ask to save. Nothing is ever terminated.
pub fn request_close(w: Win) -> bool {
    unsafe { PostMessageW(w as HWND, WM_CLOSE, 0, 0) != 0 }
}

pub fn is_open(w: Win) -> bool {
    unsafe { IsWindow(w as HWND) != 0 && IsWindowVisible(w as HWND) != 0 }
}

pub fn mouse_down() -> bool {
    unsafe { GetAsyncKeyState(VK_LBUTTON as i32) < 0 }
}

pub fn chime() {
    let dir = std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into());
    let path: Vec<u16> = format!(r"{dir}\Media\chimes.wav").encode_utf16().chain([0]).collect();
    unsafe { PlaySoundW(path.as_ptr(), std::ptr::null_mut(), SND_FILENAME | SND_ASYNC | SND_NODEFAULT) };
}
