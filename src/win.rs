//! Windows API helpers: shutdown, monitor power, idle time, processes, taskbar progress.

use std::collections::HashSet;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use windows::core::{PCWSTR, PWSTR};
use windows::Win32::Foundation::{
    CloseHandle, GetLastError, SetLastError, BOOL, ERROR_ALREADY_EXISTS, ERROR_SUCCESS, HANDLE, HWND, LPARAM, LUID,
    WAIT_OBJECT_0, WAIT_TIMEOUT, WPARAM,
};
use windows::Win32::Security::{
    AdjustTokenPrivileges, LookupPrivilegeValueW, LUID_AND_ATTRIBUTES, SE_PRIVILEGE_ENABLED, SE_SHUTDOWN_NAME,
    TOKEN_ADJUST_PRIVILEGES, TOKEN_PRIVILEGES, TOKEN_QUERY,
};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Shutdown::{
    ExitWindowsEx, EWX_FORCEIFHUNG, EWX_SHUTDOWN, SHTDN_REASON_FLAG_PLANNED, SHTDN_REASON_MAJOR_APPLICATION,
    SHTDN_REASON_MINOR_OTHER,
};
use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::System::Threading::{
    CreateEventW, CreateMutexW, GetCurrentProcess, GetCurrentProcessId, OpenEventW, OpenProcess, OpenProcessToken,
    QueryFullProcessImageNameW, SetEvent, TerminateProcess, WaitForSingleObject, EVENT_MODIFY_STATE,
    PROCESS_NAME_FORMAT, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use windows::Win32::UI::Shell::{ITaskbarList3, TaskbarList, TBPF_NOPROGRESS, TBPF_NORMAL};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetSystemMetrics, GetWindowLongW, GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId,
    IsWindowVisible, PostMessageW, SendMessageTimeoutW, SetForegroundWindow, ShowWindow, GWL_EXSTYLE, HWND_BROADCAST,
    SC_MONITORPOWER, SMTO_ABORTIFHUNG, SM_CXSCREEN, SM_CYSCREEN, SW_SHOW, WM_CLOSE, WM_PAINT, WM_SYSCOMMAND,
    WS_EX_TOOLWINDOW,
};

/// Size of the primary screen in pixels.
pub fn screen_size() -> (i32, i32) {
    unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) }
}

#[derive(Clone, Debug)]
pub struct ProcInfo {
    pub exe: String,
    pub path: String,
}

#[derive(Clone, Debug)]
pub struct CloseTarget {
    pub pid: u32,
    pub kill_now: bool,
}

fn hwnd_from(v: isize) -> HWND {
    HWND(v as *mut c_void)
}

/// Enables SeShutdownPrivilege for this process.
pub fn enable_shutdown_privilege() -> bool {
    unsafe {
        let mut token = HANDLE::default();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY, &mut token).is_err() {
            return false;
        }
        let mut luid = LUID::default();
        let mut ok = false;
        if LookupPrivilegeValueW(PCWSTR::null(), SE_SHUTDOWN_NAME, &mut luid).is_ok() {
            let tp = TOKEN_PRIVILEGES {
                PrivilegeCount: 1,
                Privileges: [LUID_AND_ATTRIBUTES { Luid: luid, Attributes: SE_PRIVILEGE_ENABLED }],
            };
            SetLastError(ERROR_SUCCESS);
            let res = AdjustTokenPrivileges(token, false, Some(&tp), 0, None, None);
            ok = res.is_ok() && GetLastError() == ERROR_SUCCESS;
        }
        let _ = CloseHandle(token);
        ok
    }
}

/// Shuts the machine down. Forces hung apps only (EWX_FORCEIFHUNG).
pub fn shutdown_pc() -> bool {
    enable_shutdown_privilege();
    unsafe {
        ExitWindowsEx(
            EWX_SHUTDOWN | EWX_FORCEIFHUNG,
            SHTDN_REASON_MAJOR_APPLICATION | SHTDN_REASON_MINOR_OTHER | SHTDN_REASON_FLAG_PLANNED,
        )
        .is_ok()
    }
}

/// Turns the display off (power state 2 = off) by broadcasting SC_MONITORPOWER.
pub fn monitor_off() {
    unsafe {
        let _ = SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SYSCOMMAND,
            WPARAM(SC_MONITORPOWER as usize),
            LPARAM(2),
            SMTO_ABORTIFHUNG,
            1000,
            None,
        );
    }
}

/// Milliseconds since the last user input (keyboard/mouse).
pub fn idle_millis() -> u32 {
    unsafe {
        let mut lii = LASTINPUTINFO { cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
        if GetLastInputInfo(&mut lii).as_bool() {
            GetTickCount().wrapping_sub(lii.dwTime)
        } else {
            0
        }
    }
}

/// Holds the single-instance lock for one profile. Dropping it releases the lock.
pub struct InstanceLock {
    mutex: isize,
    show_event: isize,
}

impl InstanceLock {
    /// Returns true once when another launch asked to show the window.
    pub fn take_show_request(&self) -> bool {
        self.show_event != 0
            && unsafe { WaitForSingleObject(HANDLE(self.show_event as *mut c_void), 0) == WAIT_OBJECT_0 }
    }
}

impl Drop for InstanceLock {
    fn drop(&mut self) {
        unsafe {
            if self.show_event != 0 {
                let _ = CloseHandle(HANDLE(self.show_event as *mut c_void));
            }
            if self.mutex != 0 {
                let _ = CloseHandle(HANDLE(self.mutex as *mut c_void));
            }
        }
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn instance_names(id: &str) -> (Vec<u16>, Vec<u16>) {
    (wide(&format!("Local\\SleepyRust_Mutex_{}", id)), wide(&format!("Local\\SleepyRust_Show_{}", id)))
}

/// Tries to become the only instance for `id`. Returns `None` when another instance already holds the lock.
pub fn acquire_instance(id: &str) -> Option<InstanceLock> {
    let (mname, ename) = instance_names(id);
    unsafe {
        // Event first, so a second launch can always signal this instance.
        let show_event = CreateEventW(None, false, false, PCWSTR(ename.as_ptr())).ok();
        let Ok(mutex) = CreateMutexW(None, false, PCWSTR(mname.as_ptr())) else {
            // Cannot create the lock: run without single-instance protection.
            if let Some(ev) = show_event {
                let _ = CloseHandle(ev);
            }
            return Some(InstanceLock { mutex: 0, show_event: 0 });
        };
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let _ = CloseHandle(mutex);
            if let Some(ev) = show_event {
                let _ = CloseHandle(ev);
            }
            return None;
        }
        Some(InstanceLock {
            mutex: mutex.0 as isize,
            show_event: show_event.map(|h| h.0 as isize).unwrap_or(0),
        })
    }
}

/// Asks the running instance for `id` to show its window.
pub fn signal_instance(id: &str) {
    let (_, ename) = instance_names(id);
    unsafe {
        if let Ok(ev) = OpenEventW(EVENT_MODIFY_STATE, false, PCWSTR(ename.as_ptr())) {
            let _ = SetEvent(ev);
            let _ = CloseHandle(ev);
        }
    }
}

struct MainWindowSearch {
    pid: u32,
    hwnd: isize,
}

unsafe extern "system" fn main_window_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let data = &mut *(lparam.0 as *mut MainWindowSearch);
    let mut wpid = 0u32;
    GetWindowThreadProcessId(hwnd, Some(&mut wpid));
    if wpid == data.pid && GetWindowTextLengthW(hwnd) > 0 {
        let mut buf = [0u16; 64];
        let n = GetWindowTextW(hwnd, &mut buf).clamp(0, buf.len() as i32) as usize;
        if n > 0 && wide_to_string(&buf[..n]) == "SleepyRust" {
            data.hwnd = hwnd.0 as isize;
            return BOOL(0);
        }
    }
    BOOL(1)
}

fn find_main_window(pid: u32) -> isize {
    let mut data = MainWindowSearch { pid, hwnd: 0 };
    unsafe {
        let _ = EnumWindows(Some(main_window_cb), LPARAM(&mut data as *mut MainWindowSearch as isize));
    }
    data.hwnd
}

/// A window hidden to the tray does not get WM_PAINT from the normal repaint requests, so
/// `update()` would stop running (timers, tray menu, restore would all freeze). This thread
/// posts WM_PAINT to the hidden main window about every 250 ms to keep the app alive.
pub fn start_hidden_wakeups() {
    std::thread::spawn(|| {
        let pid = unsafe { GetCurrentProcessId() };
        let mut hwnd = 0isize;
        loop {
            std::thread::sleep(Duration::from_millis(250));
            unsafe {
                if hwnd == 0 {
                    hwnd = find_main_window(pid);
                    if hwnd == 0 {
                        continue;
                    }
                }
                let h = hwnd_from(hwnd);
                if !IsWindowVisible(h).as_bool() {
                    let _ = PostMessageW(h, WM_PAINT, WPARAM(0), LPARAM(0));
                }
            }
        }
    });
}

/// Brings the main window to the foreground (used when restoring from tray).
pub fn force_foreground(hwnd: isize) {
    if hwnd == 0 {
        return;
    }
    unsafe {
        let h = hwnd_from(hwnd);
        let _ = ShowWindow(h, SW_SHOW);
        let _ = SetForegroundWindow(h);
    }
}

fn wide_to_string(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

fn process_path(pid: u32) -> Option<String> {
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, PROCESS_NAME_FORMAT(0), PWSTR(buf.as_mut_ptr()), &mut len).is_ok();
        let _ = CloseHandle(h);
        if ok && len > 0 {
            Some(String::from_utf16_lossy(&buf[..len as usize]))
        } else {
            None
        }
    }
}

/// Calls `f(pid, exe_file_name)` for every running process.
fn for_each_process(mut f: impl FnMut(u32, &str)) {
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return };
        let mut pe = PROCESSENTRY32W { dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        if Process32FirstW(snap, &mut pe).is_ok() {
            loop {
                let name = wide_to_string(&pe.szExeFile);
                if pe.th32ProcessID != 0 {
                    f(pe.th32ProcessID, &name);
                }
                if Process32NextW(snap, &mut pe).is_err() {
                    break;
                }
            }
        }
        let _ = CloseHandle(snap);
    }
}

/// All running processes with their exe file name (lowercase).
pub fn running_exe_set() -> HashSet<String> {
    let mut set = HashSet::new();
    for_each_process(|_, name| {
        if !name.is_empty() {
            set.insert(name.to_ascii_lowercase());
        }
    });
    set
}

/// Finds all running processes whose exe file name matches an entry (case-insensitive),
/// excluding this process.
pub fn find_targets(entries: &[(String, bool)]) -> Vec<CloseTarget> {
    let mut out = Vec::new();
    if entries.is_empty() {
        return out;
    }
    let my_pid = unsafe { GetCurrentProcessId() };
    for_each_process(|pid, name| {
        if pid == my_pid || pid == 4 {
            return;
        }
        for (exe, kill_now) in entries {
            if !exe.is_empty() && name.eq_ignore_ascii_case(exe) {
                out.push(CloseTarget { pid, kill_now: *kill_now });
                break;
            }
        }
    });
    out
}

fn process_alive(pid: u32) -> bool {
    unsafe {
        match OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE, false, pid) {
            Ok(h) => {
                let alive = WaitForSingleObject(h, 0) == WAIT_TIMEOUT;
                let _ = CloseHandle(h);
                alive
            }
            Err(_) => false,
        }
    }
}

fn terminate_pid(pid: u32) {
    unsafe {
        if let Ok(h) = OpenProcess(PROCESS_TERMINATE, false, pid) {
            let _ = TerminateProcess(h, 1);
            let _ = CloseHandle(h);
        }
    }
}

unsafe extern "system" fn close_window_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let pid = lparam.0 as u32;
    let mut wpid = 0u32;
    GetWindowThreadProcessId(hwnd, Some(&mut wpid));
    if wpid == pid && IsWindowVisible(hwnd).as_bool() {
        let _ = PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0));
    }
    BOOL(1)
}

fn post_close_to_pid(pid: u32) {
    unsafe {
        let _ = EnumWindows(Some(close_window_cb), LPARAM(pid as isize));
    }
}

/// Closes the given programs. Programs with `kill_now` are terminated directly;
/// all others receive WM_CLOSE on their visible windows, then get about 2 seconds,
/// then remaining processes are terminated. The cancel flag aborts remaining steps.
pub fn close_programs_blocking(targets: Vec<CloseTarget>, cancel: &AtomicBool) {
    let cancelled = || cancel.load(Ordering::Relaxed);
    if targets.is_empty() || cancelled() {
        return;
    }
    let mut graceful: Vec<u32> = Vec::new();
    for t in &targets {
        if cancelled() {
            return;
        }
        if t.kill_now {
            terminate_pid(t.pid);
        } else {
            post_close_to_pid(t.pid);
            graceful.push(t.pid);
        }
    }
    if graceful.is_empty() {
        return;
    }
    let start = Instant::now();
    loop {
        if cancelled() {
            return;
        }
        if start.elapsed() >= Duration::from_millis(2000) {
            break;
        }
        if graceful.iter().all(|&pid| !process_alive(pid)) {
            return;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    for pid in graceful {
        if cancelled() {
            return;
        }
        if process_alive(pid) {
            terminate_pid(pid);
        }
    }
}

unsafe extern "system" fn visible_window_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
    if IsWindowVisible(hwnd).as_bool() && GetWindowTextLengthW(hwnd) > 0 {
        let ex = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        if ex & WS_EX_TOOLWINDOW.0 == 0 {
            let mut pid = 0u32;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            if pid != 0 {
                let set = &mut *(lparam.0 as *mut HashSet<u32>);
                set.insert(pid);
            }
        }
    }
    BOOL(1)
}

/// Processes that currently show a visible top-level window. Deduplicated by exe file name.
pub fn list_windowed_processes() -> Vec<ProcInfo> {
    let my_pid = unsafe { GetCurrentProcessId() };
    let mut pids: HashSet<u32> = HashSet::new();
    unsafe {
        let _ = EnumWindows(Some(visible_window_cb), LPARAM(&mut pids as *mut HashSet<u32> as isize));
    }
    let mut seen: HashSet<String> = HashSet::new();
    let mut out: Vec<ProcInfo> = Vec::new();
    for pid in pids {
        if pid == my_pid {
            continue;
        }
        let Some(path) = process_path(pid) else { continue };
        let exe = path.rsplit(['\\', '/']).next().unwrap_or(&path).to_string();
        if exe.is_empty() {
            continue;
        }
        let lower = exe.to_ascii_lowercase();
        if seen.insert(lower) {
            out.push(ProcInfo { exe, path });
        }
    }
    out.sort_by(|a, b| a.exe.to_ascii_lowercase().cmp(&b.exe.to_ascii_lowercase()));
    out
}

/// Taskbar progress indicator (ITaskbarList3).
pub struct Taskbar {
    list: Option<ITaskbarList3>,
}

impl Taskbar {
    pub fn new() -> Self {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let list: Option<ITaskbarList3> = CoCreateInstance(&TaskbarList, None::<&windows::core::IUnknown>, CLSCTX_INPROC_SERVER).ok();
            if let Some(l) = &list {
                let _ = l.HrInit();
            }
            Self { list }
        }
    }

    pub fn set_progress(&self, hwnd: isize, completed: u64, total: u64) {
        if let Some(l) = &self.list {
            let h = hwnd_from(hwnd);
            unsafe {
                let _ = l.SetProgressState(h, TBPF_NORMAL);
                let _ = l.SetProgressValue(h, completed, total);
            }
        }
    }

    pub fn clear(&self, hwnd: isize) {
        if let Some(l) = &self.list {
            let h = hwnd_from(hwnd);
            unsafe {
                let _ = l.SetProgressState(h, TBPF_NOPROGRESS);
            }
        }
    }
}
