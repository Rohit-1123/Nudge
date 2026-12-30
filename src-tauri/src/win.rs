//! Everything that talks to Win32. Only metadata is read: a program's file name and a window's frame.
use std::{ffi::c_void, io::Write, path::{Path, PathBuf}, sync::mpsc::Sender, sync::OnceLock, time::Duration};
use windows_sys::Win32::{
    Foundation::{CloseHandle, HWND, RECT},
    Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_EXTENDED_FRAME_BOUNDS},
    Media::Audio::{PlaySoundW, SND_ASYNC, SND_FILENAME, SND_NODEFAULT},
    NetworkManagement::IpHelper::{GetExtendedTcpTable, MIB_TCPROW_OWNER_PID, TCP_TABLE_OWNER_PID_CONNECTIONS},
    Networking::WinSock::AF_INET,
    System::SystemInformation::{GetLocalTime, GetTickCount},
    System::Threading::{OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION},
    UI::{
        Accessibility::{SetWinEventHook, HWINEVENTHOOK},
        Input::KeyboardAndMouse::{GetAsyncKeyState, GetLastInputInfo, LASTINPUTINFO, VK_LBUTTON},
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
            log!("foreground hook unavailable; app blocking is off");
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
        exe_of(pid)
    }
}

fn exe_of(pid: u32) -> Option<String> {
    if pid == 0 {
        return None;
    }
    unsafe {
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

/// The program at the other end of a connection to `port` on this computer.
pub fn peer_exe(peer: u16, port: u16) -> Option<String> {
    const ROW: usize = std::mem::size_of::<MIB_TCPROW_OWNER_PID>() / 4;
    // The table can grow between asking its size and reading it, so leave room.
    let mut size = 0;
    unsafe { GetExtendedTcpTable(std::ptr::null_mut(), &mut size, 0, AF_INET as u32, TCP_TABLE_OWNER_PID_CONNECTIONS, 0) };
    let mut table = vec![0u32; size as usize / 4 + 64 * ROW];
    size = (table.len() * 4) as u32;
    let r = unsafe { GetExtendedTcpTable(table.as_mut_ptr().cast(), &mut size, 0, AF_INET as u32, TCP_TABLE_OWNER_PID_CONNECTIONS, 0) };
    if r != 0 {
        return None;
    }
    // A count, then rows of: state, local address, local port, remote address, remote port, process.
    let is = |raw: u32, port: u16| u16::from_be(raw as u16) == port;
    let row = table[1..].chunks_exact(ROW).take(table[0] as usize).find(|r| is(r[2], peer) && is(r[4], port))?;
    exe_of(row[5])
}

static LOG: OnceLock<PathBuf> = OnceLock::new();

/// Errors go to `nudge.log` beside the database. It starts afresh once it is big.
pub fn open_log(dir: &Path) {
    let path = dir.join("nudge.log");
    if std::fs::metadata(&path).is_ok_and(|m| m.len() > 256 * 1024) {
        let _ = std::fs::remove_file(&path);
    }
    let _ = LOG.set(path);
}

pub fn log(line: &str) {
    eprintln!("nudge: {line}");
    let Some(mut f) = LOG.get().and_then(|p| std::fs::OpenOptions::new().create(true).append(true).open(p).ok()) else { return };
    let mut t = unsafe { std::mem::zeroed() };
    unsafe { GetLocalTime(&mut t) };
    let _ = writeln!(f, "{}-{:02}-{:02} {:02}:{:02}:{:02} {line}", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond);
}

/// For when Nudge can't start and has no window of its own to say so.
pub fn alert(text: &str) {
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    unsafe { MessageBoxW(std::ptr::null_mut(), wide(text).as_ptr(), wide("Nudge").as_ptr(), MB_OK | MB_ICONERROR) };
}

/// A window that belongs to another visible one, such as "Save changes?". Closing it would answer for the person.
pub fn is_dialog(w: Win) -> bool {
    unsafe {
        let owner = GetWindow(w as HWND, GW_OWNER);
        !owner.is_null() && IsWindowVisible(owner) != 0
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

/// How long since the mouse or keyboard was last used. Windows says when, never what.
pub fn idle() -> Duration {
    let mut last = LASTINPUTINFO { cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
    let ms = unsafe { if GetLastInputInfo(&mut last) == 0 { 0 } else { GetTickCount().wrapping_sub(last.dwTime) } };
    Duration::from_millis(ms as u64)
}

pub fn chime() {
    let dir = std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into());
    let path: Vec<u16> = format!(r"{dir}\Media\chimes.wav").encode_utf16().chain([0]).collect();
    unsafe { PlaySoundW(path.as_ptr(), std::ptr::null_mut(), SND_FILENAME | SND_ASYNC | SND_NODEFAULT) };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_program_behind_a_connection() {
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = server.local_addr().unwrap().port();
        let client = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        let me = std::env::current_exe().unwrap().file_name().unwrap().to_string_lossy().to_lowercase();
        assert_eq!(peer_exe(client.local_addr().unwrap().port(), port), Some(me));
        assert_eq!(peer_exe(port, 1), None);
    }

    #[test]
    fn only_windows_owned_by_a_visible_one_are_dialogs() {
        let class: Vec<u16> = "STATIC".encode_utf16().chain([0]).collect();
        let make = |owner: HWND, visible: u32| unsafe {
            let style = WS_POPUP | visible;
            let (none, module) = (std::ptr::null_mut(), std::ptr::null_mut());
            CreateWindowExW(WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW, class.as_ptr(), std::ptr::null(), style, 0, 0, 1, 1, owner, none, module, std::ptr::null())
        };
        let app = make(std::ptr::null_mut(), WS_VISIBLE);
        let hidden = make(std::ptr::null_mut(), 0);
        assert!(!app.is_null() && !hidden.is_null());
        assert!(!is_dialog(app as Win));
        assert!(is_dialog(make(app, WS_VISIBLE) as Win));
        // Some programs hang their main window off a hidden one; that is still the program itself.
        assert!(!is_dialog(make(hidden, WS_VISIBLE) as Win));
        unsafe {
            DestroyWindow(app);
            DestroyWindow(hidden);
        }
    }
}
