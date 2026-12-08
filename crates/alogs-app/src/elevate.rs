// Windows' admin prompt for one program, asked from Rust: ShellExecuteExW with the "runas" verb (the same as
// right-click > Run as administrator), then a wait for the program and its exit code. Until 7 Dec 2026 PowerShell did
// this for the app (Start-Process -Verb RunAs, and Process.Start for the English OCR install); nothing here starts
// PowerShell or any script.
//
// What PowerShell was there for, and how it is kept:
// - "ShellExecuteEx called from a background thread could hang without ever showing the prompt" (the app's commands
//   run on worker threads, which have no message loop and whatever COM state the runtime left them). So the call is
//   made on a thread of its own, as Microsoft's page for ShellExecuteEx asks: COM initialised as a single-threaded
//   apartment (COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) and SEE_MASK_NOASYNC, which "must be specified if
//   the thread calling ShellExecuteEx does not have a message loop".
// - A declined prompt must be told apart from every other failure to start (Start-Process made them all look
//   declined, and the page then said "press it again" for good): ShellExecuteExW says which, ERROR_CANCELLED (1223)
//   for a declined prompt and the real error for anything else (Failure::NotStarted).
// - Managed PCs whose PowerShell is in ConstrainedLanguage mode needed their own path: there is no PowerShell now, so
//   no such case.

use std::path::Path;
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, ERROR_CANCELLED, ERROR_INVALID_HANDLE, HWND, WAIT_OBJECT_0};
use windows_sys::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE};
use windows_sys::Win32::System::Threading::{GetCurrentProcessId, GetExitCodeProcess, WaitForSingleObject, INFINITE};
use windows_sys::Win32::UI::Shell::{ShellExecuteExW, SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId, SW_HIDE};

/// Why the program didn't run.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Failure {
    /// The player said No on Windows' admin prompt.
    Declined,
    /// Windows couldn't start it, for another reason: the Windows error code (2: no such file, 1155: no such verb ...).
    NotStarted(u32),
}

/// Runs `file` with `params` as administrator: Windows shows its admin prompt, the program runs with no window, and
/// this waits for it. Ok with the program's exit code.
pub fn run_as_admin(file: &Path, params: &str) -> Result<u32, Failure> {
    run("runas", file, params, true)
}

/// Starts `file` with `params` as administrator and doesn't wait: Windows shows its admin prompt, and Ok has the started
/// program's process id (the elevated session's broker, elevated_session.rs).
pub fn start_as_admin(file: &Path, params: &str) -> Result<u32, Failure> {
    run("runas", file, params, false)
}

/// `file` started with a shell verb ("runas"; the tests use "open", which asks nothing), waited for (`wait`: its exit
/// code) or not (its process id).
fn run(verb: &str, file: &Path, params: &str, wait: bool) -> Result<u32, Failure> {
    let wide = |s: &str| -> Vec<u16> { s.encode_utf16().chain(Some(0)).collect() };
    let (verb, file, params) = (wide(verb), wide(&file.to_string_lossy()), wide(params));
    // a thread of its own, whatever thread asks (see the top of this file)
    std::thread::spawn(move || unsafe {
        let com = CoInitializeEx(null(), (COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) as u32);
        let mut info: SHELLEXECUTEINFOW = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
        // NOCLOSEPROCESS: the program's handle, to wait on. FLAG_NO_UI: no error boxes of Windows' own (the admin
        // prompt is exempt and still shows); the caller says what went wrong.
        info.fMask = SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI;
        info.hwnd = own_front_window();
        info.lpVerb = verb.as_ptr();
        info.lpFile = file.as_ptr();
        info.lpParameters = params.as_ptr();
        info.nShow = SW_HIDE as i32;
        let result = if ShellExecuteExW(&mut info) == 0 {
            match GetLastError() {
                ERROR_CANCELLED => Err(Failure::Declined),
                code => Err(Failure::NotStarted(code)),
            }
        } else if info.hProcess.is_null() {
            Err(Failure::NotStarted(ERROR_INVALID_HANDLE)) // started, but nothing to wait on (not so for a program)
        } else if !wait {
            let pid = windows_sys::Win32::System::Threading::GetProcessId(info.hProcess);
            CloseHandle(info.hProcess);
            if pid == 0 { Err(Failure::NotStarted(GetLastError())) } else { Ok(pid) }
        } else {
            let mut code = 0u32;
            let waited = WaitForSingleObject(info.hProcess, INFINITE) == WAIT_OBJECT_0 && GetExitCodeProcess(info.hProcess, &mut code) != 0;
            let result = if waited { Ok(code) } else { Err(Failure::NotStarted(GetLastError())) };
            CloseHandle(info.hProcess);
            result
        };
        if com >= 0 {
            CoUninitialize();
        }
        result
    })
    .join()
    .unwrap_or(Err(Failure::NotStarted(ERROR_INVALID_HANDLE)))
}

/// The window in front when it is this app's (the player just pressed a button in it): the admin prompt's owner, so
/// Windows shows the prompt over it. Null for anyone else's window.
fn own_front_window() -> HWND {
    unsafe {
        let front = GetForegroundWindow();
        let mut pid = 0u32;
        if !front.is_null() && GetWindowThreadProcessId(front, &mut pid) != 0 && pid == GetCurrentProcessId() {
            front
        } else {
            null_mut()
        }
    }
}

/// A program in Windows' own System32 folder, by its full path (asked of Windows, not of an environment variable: what
/// runs as administrator is never looked up along PATH).
pub fn system_program(name: &str) -> std::path::PathBuf {
    use windows_sys::Win32::System::SystemInformation::GetSystemDirectoryW;
    let mut buf = [0u16; 260];
    let len = unsafe { GetSystemDirectoryW(buf.as_mut_ptr(), buf.len() as u32) } as usize;
    let dir = if len > 0 && len < buf.len() { String::from_utf16_lossy(&buf[..len]) } else { r"C:\Windows\System32".to_string() };
    Path::new(&dir).join(name)
}

#[cfg(test)]
mod tests {
    use super::{run, run_as_admin, system_program, Failure};
    use std::path::Path;
    use std::sync::mpsc;
    use std::time::Duration;

    /// `run` on a background thread (as the app's commands call it), failing instead of hanging if it never answers.
    fn from_a_background_thread(verb: &'static str, file: std::path::PathBuf, params: &'static str) -> Result<u32, Failure> {
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || tx.send(run(verb, &file, params, true)));
        rx.recv_timeout(Duration::from_secs(60)).expect("no answer in 60 s: the call hung")
    }

    /// The case PowerShell was used for: asked from a worker thread, the program runs, is waited for and its exit code
    /// comes back. With the "open" verb (no admin prompt, so it runs anywhere) and Windows' own where.exe, which
    /// exits 0 for a file it finds and 1 for one it doesn't.
    #[test]
    fn a_background_thread_gets_the_exit_code() {
        let where_exe = system_program("where.exe");
        assert!(where_exe.is_file(), "{where_exe:?}");
        assert_eq!(from_a_background_thread("open", where_exe.clone(), "where.exe"), Ok(0));
        assert_eq!(from_a_background_thread("open", where_exe, "alogs-no-such-file-7f3a"), Ok(1));
    }

    /// Anything but a declined prompt is not "declined": a missing program and a verb Windows lacks give their own
    /// error codes (2 and 1155, the 0x80070002 and 0x80070483 the OCR install's messages show), and no error box.
    #[test]
    fn not_started_is_not_declined() {
        let missing = system_program("alogs-no-such-program-7f3a.exe");
        assert_eq!(from_a_background_thread("open", missing, ""), Err(Failure::NotStarted(2)));
        assert_eq!(from_a_background_thread("alogs-no-such-verb", system_program("where.exe"), ""), Err(Failure::NotStarted(1155)));
    }

    #[test]
    fn system_programs_are_full_paths() {
        let dism = system_program("Dism.exe");
        assert!(dism.is_absolute() && dism.is_file(), "{dism:?}");
        assert!(dism.parent().is_some_and(|dir| dir.file_name().is_some_and(|n| n.eq_ignore_ascii_case("System32"))), "{dism:?}");
        assert_eq!(dism.parent(), system_program("where.exe").parent());
        assert!(Path::new(&dism).file_name().is_some_and(|n| n == "Dism.exe"));
    }

    /// The real admin prompt, by hand (it needs someone at the PC to answer it; it changes nothing, the program it
    /// runs as administrator is Windows' where.exe looking for itself):
    /// `cargo test --bin alogs-app elevate::tests::admin_prompt_now -- --exact --ignored --nocapture`
    /// Press Yes: "ran as administrator, exit code 0". Run it again and press No: "declined".
    #[test]
    #[ignore]
    fn admin_prompt_now() {
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || tx.send(run_as_admin(&system_program("where.exe"), "where.exe")));
        let outcome = rx.recv_timeout(Duration::from_secs(120)).expect("no answer in 2 minutes: the prompt never showed, or nobody answered it");
        match outcome {
            Ok(code) => println!("ran as administrator, exit code {code}"),
            Err(Failure::Declined) => println!("declined"),
            Err(Failure::NotStarted(code)) => println!("not started: Windows error {code}"),
        }
        assert!(matches!(outcome, Ok(0) | Err(Failure::Declined)), "{outcome:?}");
    }
}
