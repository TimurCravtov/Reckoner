//! The person's own scripts on the island: choosing them, and running one in a terminal of its own.

/// Lets the person choose scripts. None, if they change their mind.
#[tauri::command(async)]
pub fn script_pick() -> Result<Vec<String>, String> {
    #[cfg(windows)]
    // The window for choosing files needs a thread that is set up for it.
    return std::thread::spawn(windows_side::pick).join().unwrap_or_else(|_| Ok(Vec::new())).map_err(|e| format!("Cannot choose files: {}", e.message()));
    #[cfg(not(windows))]
    Ok(Vec::new())
}

#[tauri::command(async)]
pub fn script_run(path: String) -> Result<(), String> {
    #[cfg(windows)]
    return windows_side::run(std::path::Path::new(&path), " & echo. & pause");
    #[cfg(not(windows))]
    Err(format!("Cannot run {path} here."))
}

#[cfg(windows)]
mod windows_side {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStrExt;
    use std::path::{Path, PathBuf};

    use windows::core::{w, Result, HSTRING, PWSTR};
    use windows::Win32::Foundation::{CloseHandle, ERROR_CANCELLED};
    use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED};
    use windows::Win32::System::Threading::{CreateProcessW, CREATE_NEW_CONSOLE, CREATE_UNICODE_ENVIRONMENT, PROCESS_INFORMATION, STARTUPINFOW};
    use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
    use windows::Win32::UI::Shell::{FileOpenDialog, IFileOpenDialog, FOS_ALLOWMULTISELECT, FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM, SIGDN_FILESYSPATH};

    pub fn pick() -> Result<Vec<String>> {
        // SAFETY: this thread is new and ends right after, and all that belongs to COM is let go before that.
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
            let picked = ask();
            CoUninitialize();
            picked
        }
    }

    unsafe fn ask() -> Result<Vec<String>> {
        let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
        dialog.SetOptions(dialog.GetOptions()? | FOS_ALLOWMULTISELECT | FOS_FILEMUSTEXIST | FOS_FORCEFILESYSTEM)?;
        dialog.SetTitle(w!("Add scripts to the island"))?;
        dialog.SetFileTypes(&[COMDLG_FILTERSPEC { pszName: w!("Go, Python and Bash scripts"), pszSpec: w!("*.go;*.py;*.sh") }])?;
        if let Err(e) = dialog.Show(None) {
            return if e.code() == ERROR_CANCELLED.to_hresult() { Ok(Vec::new()) } else { Err(e) };
        }
        let chosen = dialog.GetResults()?;
        let mut paths = Vec::new();
        for at in 0..chosen.GetCount()? {
            let name = chosen.GetItemAt(at)?.GetDisplayName(SIGDN_FILESYSPATH)?;
            paths.extend(name.to_string());
            CoTaskMemFree(Some(name.0.cast()));
        }
        Ok(paths)
    }

    fn on_path(program: &str) -> Option<PathBuf> {
        std::env::split_paths(&std::env::var_os("PATH")?)
            // Those in here only offer the Microsoft Store, or are the Bash of a Linux that knows no Windows paths.
            .filter(|dir| !dir.ends_with("WindowsApps") && !dir.to_string_lossy().to_lowercase().trim_end_matches('\\').ends_with(r"\system32"))
            .map(|dir| dir.join(program))
            .find(|file| file.is_file())
    }

    fn git_bash() -> Option<PathBuf> {
        [("ProgramFiles", r"Git\bin\bash.exe"), ("LOCALAPPDATA", r"Programs\Git\bin\bash.exe"), ("USERPROFILE", r"scoop\apps\git\current\bin\bash.exe")]
            .into_iter()
            .filter_map(|(root, rest)| Some(Path::new(&std::env::var_os(root)?).join(rest)))
            .find(|file| file.is_file())
            .or_else(|| on_path("bash.exe"))
    }

    /// The program that runs a script, and what it is told before the script's path.
    pub fn runner(script: &Path) -> std::result::Result<(PathBuf, &'static str), String> {
        let kind = script.extension().unwrap_or_default().to_string_lossy().to_lowercase();
        let (found, before, name) = match kind.as_str() {
            "go" => (on_path("go.exe"), "run ", "Go"),
            "py" => (on_path("py.exe").or_else(|| on_path("python.exe")), "", "Python"),
            "sh" => (git_bash(), "", "Git Bash"),
            _ => return Err("Only Go, Python and Bash scripts can be run.".into()),
        };
        Ok((found.ok_or(format!("{name} is not installed."))?, before))
    }

    fn wide(text: impl AsRef<std::ffi::OsStr>) -> Vec<u16> {
        text.as_ref().encode_wide().chain([0]).collect()
    }

    /// Runs it in a new terminal, in its own folder. `after` is what the terminal does once it is done.
    pub fn run(script: &Path, after: &str) -> std::result::Result<(), String> {
        let name = script.file_name().unwrap_or_default().to_string_lossy();
        if !script.is_file() {
            return Err(format!("{name} is not there any more."));
        }
        let (program, before) = runner(script)?;
        // The paths go in as variables, so that nothing in a file's name can be taken for a command.
        let mut line = wide(format!(r#"cmd /d /s /c ""%RECKONER_RUNNER%" {before}"%RECKONER_SCRIPT%"{after}""#));
        let own: [(OsString, OsString); 2] = [("RECKONER_RUNNER".into(), program.into()), ("RECKONER_SCRIPT".into(), script.into())];
        let mut variables: Vec<u16> = Vec::new();
        for (key, value) in std::env::vars_os().chain(own) {
            variables.extend(key.encode_wide().chain([u16::from(b'=')]).chain(value.encode_wide()).chain([0]));
        }
        variables.push(0);
        let shell = HSTRING::from(std::env::var_os("ComSpec").unwrap_or_else(|| r"C:\Windows\System32\cmd.exe".into()).as_os_str());
        let folder = HSTRING::from(script.parent().unwrap_or(script));
        let mut title = wide(&*name);
        // Not `std::process::Command`: that would hand on this app's own output, and the terminal would stay empty.
        let start = STARTUPINFOW { cb: size_of::<STARTUPINFOW>() as u32, lpTitle: PWSTR(title.as_mut_ptr()), ..Default::default() };
        let mut started = PROCESS_INFORMATION::default();
        // SAFETY: all that is pointed to ends in a zero and outlives the call; both handles are closed once.
        unsafe {
            CreateProcessW(&shell, Some(PWSTR(line.as_mut_ptr())), None, None, false, CREATE_NEW_CONSOLE | CREATE_UNICODE_ENVIRONMENT, Some(variables.as_ptr().cast()), &folder, &start, &mut started)
                .map_err(|e| format!("Cannot run {name}: {}", e.message()))?;
            let _ = CloseHandle(started.hThread);
            let _ = CloseHandle(started.hProcess);
        }
        Ok(())
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::windows_side::{run, runner};
    use std::time::{Duration, Instant};

    /// Each leaves a file in its own folder. Python also says whether it has a real terminal.
    #[test]
    fn runs_scripts_in_their_folder_whatever_they_are_called() {
        let dir = std::env::temp_dir().join(format!("reckoner scripts & %OS% {}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let scripts = [
            ("go", "package main\nimport \"os\"\nfunc main() { os.WriteFile(\"go.txt\", []byte(\"True\"), 0644) }\n"),
            ("py", "import sys\nopen('py.txt', 'w').write(str(sys.stdout.isatty() and sys.stdin.isatty()))\n"),
            ("sh", "[ -t 1 ] && printf True > sh.txt\n"),
        ];
        let mut expected = Vec::new();
        for (kind, text) in scripts {
            let script = dir.join(format!("a & b %OS%.{kind}"));
            std::fs::write(&script, text).unwrap();
            // Not every computer has all three.
            if runner(&script).is_ok() {
                run(&script, "").unwrap();
                expected.push(dir.join(format!("{kind}.txt")));
            }
        }
        let since = Instant::now();
        let done = |file: &std::path::PathBuf| std::fs::read_to_string(file).is_ok_and(|text| text == "True");
        while !expected.iter().all(done) && since.elapsed() < Duration::from_secs(40) {
            std::thread::sleep(Duration::from_millis(100));
        }
        let missing: Vec<_> = expected.iter().filter(|file| !done(file)).collect();
        assert!(missing.is_empty(), "{missing:?}");
        // The terminals may still have the folder open for a moment.
        for _ in 0..50 {
            if std::fs::remove_dir_all(&dir).is_ok() {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    #[test]
    fn runs_nothing_else() {
        assert!(runner(std::path::Path::new(r"C:\a.exe")).is_err());
        assert!(run(std::path::Path::new(r"C:\not there.py"), "").unwrap_err().contains("not there any more"));
    }
}
