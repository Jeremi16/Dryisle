// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Jeremi16

//! Dryisle: the docked island closes when clicked away from (plan/04). Its window never takes the keys
//! (WS_EX_NOACTIVATE), so Windows tells it of no click elsewhere (no WM_ACTIVATEAPP, no WM_KILLFOCUS); a low-level
//! mouse hook does, only while the island is open. The hook runs on a thread of its own with its own message loop, so
//! a busy island never holds the whole system's pointer up (Windows drops a hook that answers late,
//! LowLevelHooksTimeout). Its callback only posts each press's point to the island's window; the island decides there
//! whether the press was off it (`App::clicked_outside`).

use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::mpsc;
use std::time::Duration;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetMessageW, HC_ACTION, MSG, MSLLHOOKSTRUCT, PM_NOREMOVE,
    PeekMessageW, PostMessageW, PostThreadMessageW, SetWindowsHookExW, TranslateMessage,
    UnhookWindowsHookEx, WH_MOUSE_LL, WM_APP, WM_LBUTTONDOWN, WM_MBUTTONDOWN, WM_QUIT,
    WM_RBUTTONDOWN, WM_XBUTTONDOWN,
};

/// A press anywhere while the island is open: its point on the screen, x in wParam and y in lParam.
pub const OUTSIDE_MESSAGE: u32 = WM_APP + 0x62;

/// The island's window, for the hook's callback.
static TARGET: AtomicIsize = AtomicIsize::new(0);

/// The hook, set while this lives.
pub struct Outside {
    thread: u32,
}

impl Outside {
    /// Hooks the mouse for `island`, on a new thread; `None` if the hook could not be set.
    pub fn start(island: HWND) -> Option<Outside> {
        TARGET.store(island.0 as isize, Ordering::Relaxed);
        let (told, heard) = mpsc::channel();
        std::thread::Builder::new()
            .name("dryisle-outside".into())
            .spawn(move || hook_thread(told))
            .ok()?;
        let thread = heard.recv_timeout(Duration::from_millis(500)).ok()??;
        Some(Outside { thread })
    }
}

impl Drop for Outside {
    fn drop(&mut self) {
        let _ = unsafe { PostThreadMessageW(self.thread, WM_QUIT, WPARAM(0), LPARAM(0)) };
    }
}

fn hook_thread(told: mpsc::Sender<Option<u32>>) {
    unsafe {
        let mut message = MSG::default();
        // The thread's queue made first, so the quit posted to it is never lost.
        let _ = PeekMessageW(&mut message, None, 0, 0, PM_NOREMOVE);
        let instance = GetModuleHandleW(None).ok();
        let hook = SetWindowsHookExW(WH_MOUSE_LL, Some(pressed), instance.map(Into::into), 0);
        let _ = told.send(hook.is_ok().then(|| GetCurrentThreadId()));
        let Ok(hook) = hook else {
            return;
        };
        while GetMessageW(&mut message, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
        let _ = UnhookWindowsHookEx(hook);
    }
}

unsafe extern "system" fn pressed(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32
        && matches!(
            wparam.0 as u32,
            WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN | WM_XBUTTONDOWN
        )
    {
        let island = TARGET.load(Ordering::Relaxed);
        if island != 0 && lparam.0 != 0 {
            // Per-monitor-aware screen pixels, as the island's own.
            let point = unsafe { (*(lparam.0 as *const MSLLHOOKSTRUCT)).pt };
            let _ = unsafe {
                PostMessageW(
                    Some(HWND(island as *mut _)),
                    OUTSIDE_MESSAGE,
                    WPARAM(point.x as isize as usize),
                    LPARAM(point.y as isize),
                )
            };
        }
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}
