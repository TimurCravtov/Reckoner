//! The person's own scripts on the island: running one in a terminal of its own.

#[tauri::command(async)]
pub fn script_run(path: String) -> Result<(), String> {
    #[cfg(windows)]
    return windows_side::run(std::path::Path::new(&path));
    #[cfg(not(windows))]
    Err(format!("Cannot run {path} here."))
}

#[cfg(windows)]
mod windows_side {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStrExt;
    use std::path::{Path, PathBuf};

    use windows::core::{HSTRING, PWSTR};
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{CreateProcessW, CREATE_NEW_CONSOLE, CREATE_UNICODE_ENVIRONMENT, PROCESS_INFORMATION, STARTUPINFOW};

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

    /// Runs it in a new terminal, in its own folder. The terminal waits for a key once it is done.
    pub fn run(script: &Path) -> std::result::Result<(), String> {
        let name = script.file_name().unwrap_or_default().to_string_lossy();
        if !script.is_file() {
            return Err(format!("{name} is not there any more."));
        }
        let (program, before) = runner(script)?;
        // The paths go in as variables, so that nothing in a file's name can be taken for a command.
        let mut line = wide(format!(r#"cmd /d /s /c ""%RECKONER_RUNNER%" {before}"%RECKONER_SCRIPT%" & echo. & pause""#));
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

    #[test]
    fn runs_nothing_else() {
        assert!(runner(std::path::Path::new(r"C:\a.exe")).is_err());
        assert!(run(std::path::Path::new(r"C:\not there.py")).unwrap_err().contains("not there any more"));
    }
}
