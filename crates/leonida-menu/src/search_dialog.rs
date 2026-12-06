//! A standard Unicode EDIT control supplies Windows IME and clipboard support.
use std::sync::{Mutex, atomic::{AtomicBool, Ordering}};
use windows_sys::Win32::{
    Foundation::*,
    System::LibraryLoader::GetModuleHandleW,
    UI::{WindowsAndMessaging::*, Input::{KeyboardAndMouse::SetFocus, Ime::*}},
};

static ACTIVE: AtomicBool = AtomicBool::new(false);
static RESULT: Mutex<Option<String>> = Mutex::new(None);
pub fn active() -> bool { ACTIVE.load(Ordering::Acquire) }
pub fn take() -> Option<String> { RESULT.lock().unwrap_or_else(|e| e.into_inner()).take() }
fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }

pub fn open(initial: String) {
    if ACTIVE.swap(true, Ordering::AcqRel) { return; }
    if std::thread::Builder::new().name("ghst-search-ime".into()).spawn(move || {
        // All handles and the message loop belong to this dedicated UI thread.
        unsafe { run(&initial); }
        ACTIVE.store(false, Ordering::Release);
    }).is_err() { ACTIVE.store(false, Ordering::Release); }
}

unsafe fn run(initial: &str) {
    unsafe {
        let owner = GetForegroundWindow();
        let mut rect: RECT = std::mem::zeroed();
        GetWindowRect(owner, &mut rect);
        let instance = GetModuleHandleW(std::ptr::null());
        let hwnd = CreateWindowExW(WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            windows_sys::w!("STATIC"),
            windows_sys::w!("GHST 搜索：中文 / 全拼 / 首字母 — Enter 确认，Esc 取消"),
            WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_VISIBLE,
            rect.left + 80, rect.top + 120, 620, 110,
            owner, std::ptr::null_mut(), instance, std::ptr::null());
        if hwnd.is_null() { return; }
        let text = wide(initial);
        let edit = CreateWindowExW(WS_EX_CLIENTEDGE, windows_sys::w!("EDIT"), text.as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | ES_AUTOHSCROLL as u32,
            12, 16, 580, 30, hwnd, std::ptr::null_mut(), instance, std::ptr::null());
        if edit.is_null() { DestroyWindow(hwnd); return; }
        // Explicit association also supports hosts that disabled their own IME.
        let ime = ImmCreateContext();
        let previous = if !ime.is_null() { ImmAssociateContext(edit, ime) } else { std::ptr::null_mut() };
        SendMessageW(edit, 0x00C5 /* EM_SETLIMITTEXT */, 128, 0);
        SendMessageW(edit, 0x00B1 /* EM_SETSEL */, 0, -1);
        SetForegroundWindow(hwnd);
        SetFocus(edit);
        let mut msg: MSG = std::mem::zeroed();
        while IsWindow(hwnd) != 0 && GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            let context = ImmGetContext(edit);
            let composing = !context.is_null() && ImmGetCompositionStringW(context, GCS_COMPSTR, std::ptr::null_mut(), 0) > 0;
            if !context.is_null() { ImmReleaseContext(edit, context); }
            if msg.message == WM_KEYDOWN && !composing && matches!(msg.wParam, 0x0D | 0x1B) {
                if msg.wParam == 0x0D {
                    let mut buf = vec![0u16; (GetWindowTextLengthW(edit) + 1).max(1) as usize];
                    let n = GetWindowTextW(edit, buf.as_mut_ptr(), buf.len() as i32);
                    *RESULT.lock().unwrap_or_else(|e| e.into_inner()) = Some(String::from_utf16_lossy(&buf[..n.max(0) as usize]));
                }
                break;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        if !ime.is_null() {
            if IsWindow(edit) != 0 { ImmAssociateContext(edit, previous); }
            ImmDestroyContext(ime);
        }
        if IsWindow(hwnd) != 0 { DestroyWindow(hwnd); }
        if IsWindow(owner) != 0 { SetForegroundWindow(owner); }
    }
}
