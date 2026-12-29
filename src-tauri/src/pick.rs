//! Windows' own window for choosing files and folders.

/// `what` is "scripts", "files" or "folders". None, if the person changes their mind.
#[tauri::command(async)]
pub fn pick(what: String) -> Result<Vec<String>, String> {
    #[cfg(windows)]
    // The window needs a thread that is set up for it.
    return std::thread::spawn(move || windows_side::pick(&what)).join().unwrap_or_else(|_| Ok(Vec::new())).map_err(|e| format!("Cannot choose files: {}", e.message()));
    #[cfg(not(windows))]
    Err(format!("Cannot choose {what} here."))
}

#[cfg(windows)]
mod windows_side {
    use windows::core::{w, Result};
    use windows::Win32::Foundation::ERROR_CANCELLED;
    use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED};
    use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
    use windows::Win32::UI::Shell::{FileOpenDialog, IFileOpenDialog, FOS_ALLOWMULTISELECT, FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS, SIGDN_FILESYSPATH};

    pub fn pick(what: &str) -> Result<Vec<String>> {
        // SAFETY: this thread is new and ends right after, and all that belongs to COM is let go before that.
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
            let picked = ask(what);
            CoUninitialize();
            picked
        }
    }

    unsafe fn ask(what: &str) -> Result<Vec<String>> {
        let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
        dialog.SetOptions(dialog.GetOptions()? | FOS_ALLOWMULTISELECT | FOS_FILEMUSTEXIST | FOS_FORCEFILESYSTEM)?;
        match what {
            "scripts" => {
                dialog.SetTitle(w!("Add scripts to the island"))?;
                dialog.SetFileTypes(&[COMDLG_FILTERSPEC { pszName: w!("Go, Python and Bash scripts"), pszSpec: w!("*.go;*.py;*.sh") }])?;
            }
            "folders" => {
                dialog.SetTitle(w!("Pin folders to Home"))?;
                dialog.SetOptions(dialog.GetOptions()? | FOS_PICKFOLDERS)?;
            }
            _ => dialog.SetTitle(w!("Pin files to Home"))?,
        }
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
}
