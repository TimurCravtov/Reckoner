//! What Explorer's own menus do to files: "Open with", the clipboard, properties, and the whole of its menu.

use serde::Serialize;

/// An app that says it can open a file.
#[derive(Serialize)]
pub struct Opener {
    /// What Windows knows it by.
    id: String,
    name: String,
    /// A PNG, or nothing.
    icon: Vec<u8>,
}

/// What can be done by name. Anything else is up to the person, in Windows' own menu.
#[cfg(windows)]
const VERBS: [&str; 5] = ["cut", "copy", "link", "properties", "runas"];

/// Off the page's own thread, for as long as it takes.
#[cfg(windows)]
async fn on_shell<T: Send + 'static>(what: &'static str, work: impl FnOnce() -> windows::core::Result<T> + Send + 'static) -> Result<T, String> {
    let done = tauri::async_runtime::spawn_blocking(move || windows_side::with_shell(work)).await.map_err(|e| e.to_string())?;
    done.map_err(|e| format!("{what}: {}", e.message()))
}

/// The apps for this file or folder: those Windows suggests, and those that put themselves in Explorer's menu.
#[tauri::command]
pub async fn open_with_apps(path: String) -> Result<Vec<Opener>, String> {
    #[cfg(windows)]
    return on_shell("Cannot list the apps", move || windows_side::openers(&path)).await;
    #[cfg(not(windows))]
    Ok(path.chars().take(0).map(|_| Opener { id: String::new(), name: String::new(), icon: Vec::new() }).collect())
}

/// Opens it in the app with this id, or lets the person choose one.
#[tauri::command]
pub async fn open_with(path: String, id: Option<String>) -> Result<(), String> {
    let path = crate::zips::on_disk(path)?;
    #[cfg(windows)]
    return on_shell("Cannot open the file", move || match id {
        Some(id) => windows_side::open_with(&path, &id),
        None => windows_side::choose(&path),
    })
    .await;
    #[cfg(not(windows))]
    Err(format!("Cannot choose an app for {path} here ({id:?})."))
}

/// Returns once it is done, also with what it asks the person on the way.
#[tauri::command]
pub async fn shell_do(paths: Vec<String>, verb: String) -> Result<(), String> {
    #[cfg(windows)]
    {
        if paths.is_empty() {
            return Ok(());
        }
        let verb = VERBS.into_iter().find(|v| *v == verb).ok_or("Windows cannot do that.")?;
        on_shell("Windows could not do that", move || windows_side::act(paths, verb)).await
    }
    #[cfg(not(windows))]
    Err(format!("Cannot {verb} {} items here.", paths.len()))
}

/// Puts what was cut or copied, here or in Explorer, into this folder. False if there is nothing.
#[tauri::command]
pub async fn shell_paste(folder: String) -> Result<bool, String> {
    #[cfg(windows)]
    return on_shell("Cannot paste", move || windows_side::paste(folder)).await;
    #[cfg(not(windows))]
    Err(format!("Cannot paste into {folder} here."))
}

/// Windows' own menu at the pointer: for these, or, if there are none, for the folder they would be in.
#[tauri::command]
pub async fn shell_menu(folder: String, paths: Vec<String>) -> Result<(), String> {
    #[cfg(windows)]
    return on_shell("Cannot show the menu", move || {
        windows_side::menu(&if paths.is_empty() { windows_side::Of::Folder(folder) } else { windows_side::Of::Items(paths) })
    })
    .await;
    #[cfg(not(windows))]
    Err(format!("There is no other menu for {folder} here ({}).", paths.len()))
}

#[cfg(windows)]
mod windows_side {
    use std::cell::RefCell;
    use std::path::Path;

    use windows::core::{w, Interface, Result, BOOL, HSTRING, PCSTR, PCWSTR, PWSTR};
    use windows::Win32::Foundation::{LocalFree, ERROR_CANCELLED, HANDLE, HGLOBAL, HLOCAL, HWND, LPARAM, LRESULT, POINT, WPARAM};
    use windows::Win32::System::Com::{CoCreateInstance, CoTaskMemFree, IDataObject, CLSCTX_ALL, DVASPECT_CONTENT, FORMATETC, TYMED_HGLOBAL};
    use windows::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, IsClipboardFormatAvailable, OpenClipboard, RegisterClipboardFormatW, SetClipboardData,
    };
    use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
    use windows::Win32::System::Registry::{RegCloseKey, RegEnumKeyExW, RegGetValueW, RegOpenKeyExW, HKEY, HKEY_CLASSES_ROOT, KEY_READ, RRF_RT_REG_SZ};
    use windows::Win32::System::Ole::{
        OleFlushClipboard, OleGetClipboard, OleInitialize, OleSetClipboard, OleUninitialize, ReleaseStgMedium, CF_HDROP, DROPEFFECT_COPY,
        DROPEFFECT_LINK, DROPEFFECT_MOVE,
    };
    use windows::Win32::System::Threading::GetCurrentProcessId;
    use windows::Win32::UI::Shell::Common::ITEMIDLIST;
    use windows::Win32::UI::Shell::{
        CommandLineToArgvW, DragQueryFileW, SHLoadIndirectString, BHID_DataObject, BHID_SFUIObject, BHID_SFViewObject, FileOperation, IAssocHandler, IContextMenu, IContextMenu2, IContextMenu3, IFileOperation, ILFree, IShellItem,
        IShellItemArray, SHAssocEnumHandlers, SHCreateItemFromParsingName, SHCreateShellItemArrayFromIDLists, SHCreateThreadRef, SHOpenWithDialog, SHParseDisplayName,
        SHSetThreadRef, ASSOC_FILTER_RECOMMENDED, CFSTR_PREFERREDDROPEFFECT, COPYENGINE_E_USER_CANCELLED, DROPFILES, HDROP, FILEOPERATION_FLAGS, FOF_ALLOWUNDO,
        FOF_NOCONFIRMMKDIR, FOF_RENAMEONCOLLISION, SICHINT_CANONICAL, CMF_NORMAL, CMIC_MASK_PTINVOKE, CMINVOKECOMMANDINFOEX, OAIF_ALLOW_REGISTRATION, OAIF_EXEC,
        OAIF_REGISTER_EXT, OPENASINFO,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow, DispatchMessageW, GetCursorPos, GetForegroundWindow,
        GetWindowThreadProcessId, MsgWaitForMultipleObjects, PeekMessageW, RegisterClassW, SetForegroundWindow, TrackPopupMenuEx, TranslateMessage, HMENU,
        MSG, PM_REMOVE, QS_ALLINPUT, SW_SHOWNORMAL, TPM_RETURNCMD, TPM_RIGHTBUTTON, WM_DRAWITEM, WM_INITMENUPOPUP, WM_MEASUREITEM, WM_MENUCHAR,
        WNDCLASSW, WS_EX_TOOLWINDOW, WS_POPUP,
    };

    use super::Opener;

    /// The commands of a menu are numbered from here.
    const FIRST: u32 = 1;
    /// The verb is also given in wide letters (CMIC_MASK_UNICODE, which the metadata leaves out).
    const UNICODE: u32 = 0x4000;

    pub enum Of {
        Items(Vec<String>),
        /// A folder's own background.
        Folder(String),
    }

    /// A thread of its own, set up as the shell wants it. Windows goes on with some things by itself, such as copying, or
    /// a window with properties: the thread stays until they are through.
    pub fn with_shell<T: Send + 'static>(work: impl FnOnce() -> Result<T> + Send + 'static) -> Result<T> {
        let thread = std::thread::spawn(move || {
            // SAFETY: undone below on the same thread, once everything made in between is gone. `count` stays until nobody
            // holds on to the thread any more.
            unsafe {
                OleInitialize(None)?;
                let mut count = Box::new(0i32);
                let at: *mut i32 = &mut *count;
                let mut held = None;
                let counted = SHCreateThreadRef(at, &mut held).is_ok() && SHSetThreadRef(held.as_ref()).is_ok();
                let done = work();
                if counted {
                    drop(held);
                    while at.read_volatile() > 0 {
                        MsgWaitForMultipleObjects(None, false, 200, QS_ALLINPUT);
                        pump();
                    }
                    let _ = SHSetThreadRef(None);
                }
                pump();
                OleUninitialize();
                done
            }
        });
        thread.join().unwrap_or_else(|_| Err(windows::core::Error::from(windows::Win32::Foundation::E_FAIL)))
    }

    unsafe fn pump() {
        let mut message = MSG::default();
        while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }

    /// Reckoner's window, if it is in front, for Windows to put its own over.
    unsafe fn owner() -> HWND {
        let front = GetForegroundWindow();
        let mut process = 0;
        GetWindowThreadProcessId(front, Some(&mut process));
        if process == GetCurrentProcessId() { front } else { HWND::default() }
    }

    unsafe fn text(from: PWSTR) -> String {
        let text = from.to_string().unwrap_or_default();
        CoTaskMemFree(Some(from.0.cast()));
        text
    }

    fn handlers(path: &str) -> Result<Vec<(String, IAssocHandler)>> {
        // By its ending, or, for a file without one, by its whole name.
        let name = Path::new(path).extension().map(|end| format!(".{}", end.to_string_lossy())).unwrap_or_else(|| ".".into());
        let mut found = Vec::new();
        // SAFETY: `next` has room for the one asked for.
        unsafe {
            let all = SHAssocEnumHandlers(&HSTRING::from(name), ASSOC_FILTER_RECOMMENDED)?;
            let mut next = [None];
            while all.Next(&mut next, None).is_ok() {
                let Some(handler) = next[0].take() else { break };
                found.push((text(handler.GetName()?), handler));
            }
        }
        Ok(found)
    }

    /// A program that is started with a line from the registry, in which "%1" stands for the file.
    struct Program {
        id: String,
        name: String,
        line: Vec<String>,
    }

    /// Editors that other programs do not always learn of: VS Code is only in the short menu of Windows 11.
    const EDITORS: [&str; 4] = ["Code.exe", "Code - Insiders.exe", "Cursor.exe", "Windsurf.exe"];

    fn value(key: &str, name: Option<&str>) -> Option<String> {
        let mut text = vec![0u16; 2048];
        let mut size = (text.len() * 2) as u32;
        let name = name.map(HSTRING::from);
        let name = name.as_ref().map_or(PCWSTR::null(), |name| PCWSTR(name.as_ptr()));
        // SAFETY: `text` has room for as many bytes as `size` says.
        let read = unsafe { RegGetValueW(HKEY_CLASSES_ROOT, &HSTRING::from(key), name, RRF_RT_REG_SZ, None, Some(text.as_mut_ptr().cast()), Some(&mut size)) };
        let end = text.iter().position(|c| *c == 0)?;
        read.is_ok().then(|| String::from_utf16_lossy(&text[..end]))
    }

    fn keys(of: &str) -> Vec<String> {
        let mut found = Vec::new();
        // SAFETY: `name` has room for the longest name a key can have; the key is closed again.
        unsafe {
            let mut key = HKEY::default();
            if RegOpenKeyExW(HKEY_CLASSES_ROOT, &HSTRING::from(of), None, KEY_READ, &mut key).is_err() {
                return found;
            }
            let mut name = [0u16; 256];
            let mut len = name.len() as u32;
            while RegEnumKeyExW(key, found.len() as u32, Some(PWSTR(name.as_mut_ptr())), &mut len, None, None, None, None).is_ok() {
                found.push(String::from_utf16_lossy(&name[..len as usize]));
                len = name.len() as u32;
            }
            let _ = RegCloseKey(key);
        }
        found
    }

    /// The program and what it is started with, each on its own.
    fn split(line: &str) -> Vec<String> {
        let mut count = 0;
        // SAFETY: what comes back is `count` texts, given back once they are copied.
        unsafe {
            let all = CommandLineToArgvW(&HSTRING::from(line), &mut count);
            if all.is_null() {
                return Vec::new();
            }
            let parts = std::slice::from_raw_parts(all, count as usize).iter().map(|part| part.to_string().unwrap_or_default()).collect();
            let _ = LocalFree(Some(HLOCAL(all.cast())));
            parts
        }
    }

    /// "Open Folder as WebStorm Project" is "WebStorm" under "Open with".
    pub fn short(label: &str) -> String {
        let label = label.replace('&', "");
        let rest = ["Open Folder as ", "Open with ", "Edit with ", "Open "].iter().find_map(|start| label.strip_prefix(start)).unwrap_or(&label);
        let rest = rest.strip_suffix(" Project").or_else(|| rest.strip_suffix(" here")).unwrap_or(rest);
        rest.trim().to_string()
    }

    const STANDS_FOR: [&str; 4] = ["%1", "%V", "%v", "%L"];

    fn program(id: String, name: String, line: &str) -> Option<Program> {
        let line = split(line);
        let takes_one = line.iter().skip(1).any(|part| STANDS_FOR.iter().any(|mark| part.contains(mark)));
        (takes_one && Path::new(&line[0]).is_file() && !name.is_empty()).then_some(Program { id, name, line })
    }

    /// Those that put themselves in Explorer's menu, for files or for folders.
    fn programs(folder: bool) -> Vec<Program> {
        let shell = if folder { "Directory\\shell" } else { "*\\shell" };
        let editors = EDITORS.iter().filter_map(|exe| {
            let line = value(&format!("Applications\\{exe}\\shell\\open\\command"), None)?;
            let name = crate::apps::name_of(split(&line).first()?)?;
            program(format!("editor:{exe}"), name, &line)
        });
        let others = keys(shell).into_iter().filter_map(|verb| {
            let key = format!("{shell}\\{verb}");
            // Explorer shows these only with Shift held, or never.
            if ["Extended", "LegacyDisable", "ProgrammaticAccessOnly"].iter().any(|mark| value(&key, Some(mark)).is_some()) {
                return None;
            }
            let label = value(&key, Some("MUIVerb")).or_else(|| value(&key, None)).filter(|label| !label.is_empty()).unwrap_or(verb);
            let mut text = [0u16; 256];
            // SAFETY: a plain call. It turns "@some.dll,-12" into the words kept there, and leaves others as they are.
            let label = match unsafe { SHLoadIndirectString(&HSTRING::from(&label), &mut text, None) } {
                Ok(()) => String::from_utf16_lossy(&text[..text.iter().position(|c| *c == 0).unwrap_or(0)]),
                Err(_) => return None,
            };
            program(format!("menu:{key}"), short(&label), &value(&format!("{key}\\command"), None)?)
        });
        editors.chain(others).collect()
    }

    fn start(program: &Program, path: &str) -> Result<()> {
        let mut parts = program.line.iter().map(|part| STANDS_FOR.iter().fold(part.clone(), |part, mark| part.replace(mark, path)));
        let mut command = std::process::Command::new(parts.next().unwrap_or_default());
        let folder = if Path::new(path).is_dir() { Some(Path::new(path)) } else { Path::new(path).parent() };
        if let Some(folder) = folder {
            command.current_dir(folder);
        }
        command.args(parts).spawn().map(|_| ()).map_err(windows::core::Error::from)
    }

    pub fn openers(path: &str) -> Result<Vec<Opener>> {
        let folder = Path::new(path).is_dir();
        let mut found = if folder { Vec::new() } else { suggested(path).unwrap_or_default() };
        for Program { id, name, line } in programs(folder) {
            let known = |opener: &Opener| opener.name.eq_ignore_ascii_case(&name) || opener.id.eq_ignore_ascii_case(&line[0]);
            if !found.iter().any(known) {
                found.push(Opener { id, name, icon: crate::apps::icon_of(&line[0]).unwrap_or_default() });
            }
        }
        Ok(found)
    }

    fn suggested(path: &str) -> Result<Vec<Opener>> {
        let mut found: Vec<Opener> = Vec::new();
        for (id, handler) in handlers(path)? {
            // SAFETY: a plain call.
            let name = unsafe { handler.GetUIName().map(|name| text(name)) }.unwrap_or_default();
            // Windows also remembers programs that are gone.
            let gone = Path::new(&id).is_absolute() && !Path::new(&id).is_file();
            if gone || name.is_empty() || found.iter().any(|known| known.name == name) {
                continue;
            }
            found.push(Opener { icon: crate::apps::icon_of(&id).unwrap_or_default(), id, name });
        }
        Ok(found)
    }

    unsafe fn item(path: &str) -> Result<IShellItem> {
        SHCreateItemFromParsingName(&HSTRING::from(path), None)
    }

    pub fn open_with(path: &str, id: &str) -> Result<()> {
        if let Some(program) = programs(Path::new(path).is_dir()).iter().find(|program| program.id == id) {
            return start(program, path);
        }
        let handler = handlers(path)?.into_iter().find(|(known, _)| known == id).ok_or_else(|| windows::core::Error::from(windows::Win32::Foundation::E_INVALIDARG))?.1;
        // SAFETY: plain calls.
        unsafe {
            let file: IDataObject = item(path)?.BindToHandler(None, &BHID_DataObject)?;
            handler.Invoke(&file)
        }
    }

    fn unless_cancelled(done: Result<()>) -> Result<()> {
        done.or_else(|e| if e.code() == ERROR_CANCELLED.to_hresult() { Ok(()) } else { Err(e) })
    }

    /// Windows' own "How do you want to open this file?".
    pub fn choose(path: &str) -> Result<()> {
        let path = HSTRING::from(path);
        let about = OPENASINFO { pcszFile: PCWSTR(path.as_ptr()), pcszClass: PCWSTR::null(), oaifInFlags: OAIF_ALLOW_REGISTRATION | OAIF_REGISTER_EXT | OAIF_EXEC };
        // SAFETY: `path` outlives the call.
        unless_cancelled(unsafe { SHOpenWithDialog(Some(owner()), &about) })
    }

    unsafe fn items(paths: &[String]) -> Result<IShellItemArray> {
        let mut lists: Vec<*const ITEMIDLIST> = Vec::new();
        let mut fill = || {
            for path in paths {
                let mut list = std::ptr::null_mut();
                SHParseDisplayName(&HSTRING::from(path), None, &mut list, 0, None)?;
                lists.push(list);
            }
            Ok(())
        };
        let filled = fill();
        let found = filled.and_then(|()| SHCreateShellItemArrayFromIDLists(&lists));
        lists.iter().for_each(|list| ILFree(Some(*list)));
        found
    }

    /// Only for things in one folder: Windows has no menu for more.
    unsafe fn menu_of(of: &Of) -> Result<IContextMenu> {
        match of {
            Of::Folder(path) => item(path)?.BindToHandler(None, &BHID_SFViewObject),
            Of::Items(paths) => items(paths)?.BindToHandler(None, &BHID_SFUIObject),
        }
    }

    struct Popup(HMENU);

    impl Drop for Popup {
        fn drop(&mut self) {
            // SAFETY: made by `filled`, and not used after this.
            let _ = unsafe { DestroyMenu(self.0) };
        }
    }

    /// The menu has to be filled in before any of its commands works.
    unsafe fn filled(menu: &IContextMenu) -> Result<Popup> {
        let popup = Popup(CreatePopupMenu()?);
        menu.QueryContextMenu(popup.0, 0, FIRST, 0x7fff, CMF_NORMAL).ok()?;
        Ok(popup)
    }

    pub fn act(paths: Vec<String>, verb: &str) -> Result<()> {
        match verb {
            "cut" | "copy" => hold(&paths, verb == "cut"),
            _ => invoke(&Of::Items(paths), verb),
        }
    }

    /// Puts these on the clipboard. In the plain form that every program can read.
    fn hold(paths: &[String], cut: bool) -> Result<()> {
        // The names one after the other, each with a zero after it, and one more at the end.
        let names: Vec<u8> = paths.iter().flat_map(|path| path.encode_utf16().chain([0])).chain([0]).flat_map(u16::to_ne_bytes).collect();
        let about = DROPFILES { pFiles: size_of::<DROPFILES>() as u32, fWide: true.into(), ..Default::default() };
        let effect = if cut { DROPEFFECT_MOVE } else { DROPEFFECT_COPY | DROPEFFECT_LINK };
        // SAFETY: `about` is plain numbers without gaps. The clipboard is let go of whatever happens in between.
        unsafe {
            let about = std::slice::from_raw_parts((&raw const about).cast::<u8>(), size_of::<DROPFILES>());
            let files = memory(&[about, &names].concat())?;
            let effect = memory(&effect.0.to_ne_bytes())?;
            let mut tries = 0;
            // Another program may be busy with it.
            while let Err(e) = OpenClipboard(None) {
                tries += 1;
                if tries > 10 {
                    return Err(e);
                }
                std::thread::sleep(std::time::Duration::from_millis(30));
            }
            let done = EmptyClipboard()
                .and_then(|()| SetClipboardData(CF_HDROP.0.into(), Some(HANDLE(files.0))))
                .and_then(|_| SetClipboardData(effect_format().cfFormat.into(), Some(HANDLE(effect.0))));
            CloseClipboard()?;
            done.map(|_| ())
        }
    }

    /// Memory that can be given to the clipboard.
    unsafe fn memory(bytes: &[u8]) -> Result<HGLOBAL> {
        let memory = GlobalAlloc(GMEM_MOVEABLE, bytes.len())?;
        let at = GlobalLock(memory).cast::<u8>();
        if at.is_null() {
            return Err(windows::core::Error::from_thread());
        }
        at.copy_from_nonoverlapping(bytes.as_ptr(), bytes.len());
        let _ = GlobalUnlock(memory);
        Ok(memory)
    }

    /// Whether files are to be moved or copied.
    unsafe fn effect_format() -> FORMATETC {
        FORMATETC {
            cfFormat: RegisterClipboardFormatW(CFSTR_PREFERREDDROPEFFECT) as u16,
            ptd: std::ptr::null_mut(),
            dwAspect: DVASPECT_CONTENT.0,
            lindex: -1,
            tymed: TYMED_HGLOBAL.0 as u32,
        }
    }

    fn invoke(of: &Of, verb: &str) -> Result<()> {
        let (narrow, wide) = (format!("{verb}\0"), HSTRING::from(verb));
        // SAFETY: both spellings of the verb outlive the call.
        unsafe {
            let menu = menu_of(of)?;
            let _popup = filled(&menu)?;
            let about = CMINVOKECOMMANDINFOEX {
                cbSize: size_of::<CMINVOKECOMMANDINFOEX>() as u32,
                fMask: UNICODE,
                hwnd: owner(),
                lpVerb: PCSTR(narrow.as_ptr()),
                lpVerbW: PCWSTR(wide.as_ptr()),
                nShow: SW_SHOWNORMAL.0,
                ..Default::default()
            };
            unless_cancelled(menu.InvokeCommand((&raw const about).cast()))?;
        }
        Ok(())
    }

    pub fn paste(folder: String) -> Result<bool> {
        // SAFETY: plain calls; what they give is let go by itself.
        unsafe {
            if IsClipboardFormatAvailable(CF_HDROP.0.into()).is_err() {
                return Ok(false);
            }
            let held = OleGetClipboard()?;
            let cut = wants_move(&held);
            let all = files_of(&held)?.iter().map(|path| item(path)).collect::<Result<Vec<_>>>()?;
            let to = item(&folder)?;
            // Whether everything is in this folder already.
            let here = |file: &IShellItem| file.GetParent()?.Compare(&to, SICHINT_CANONICAL.0 as u32);
            let same = all.iter().all(|file| here(file).is_ok_and(|order| order == 0));
            if cut && same {
                return Ok(true);
            }
            let work: IFileOperation = CoCreateInstance(&FileOperation, None, CLSCTX_ALL)?;
            // A copy beside the original gets a name of its own. Elsewhere Windows asks what to do.
            let rename = if same { FOF_RENAMEONCOLLISION } else { FILEOPERATION_FLAGS(0) };
            work.SetOperationFlags(FOF_ALLOWUNDO | FOF_NOCONFIRMMKDIR | rename)?;
            work.SetOwnerWindow(owner())?;
            for file in &all {
                if cut { work.MoveItem(file, &to, None, None) } else { work.CopyItem(file, &to, None, None) }?;
            }
            let done = work.PerformOperations();
            if done.as_ref().is_err_and(|e| e.code() == COPYENGINE_E_USER_CANCELLED) {
                return Ok(true);
            }
            done?;
            // What was cut can only be put down once.
            if cut && !work.GetAnyOperationsAborted()?.as_bool() {
                let _ = OleSetClipboard(None);
            }
        }
        Ok(true)
    }

    unsafe fn files_of(held: &IDataObject) -> Result<Vec<String>> {
        let mut medium = held.GetData(&FORMATETC { cfFormat: CF_HDROP.0, ..effect_format() })?;
        let files = HDROP(medium.u.hGlobal.0);
        let paths = (0..DragQueryFileW(files, u32::MAX, None))
            .map(|i| {
                let mut path = vec![0u16; DragQueryFileW(files, i, None) as usize + 1];
                let len = DragQueryFileW(files, i, Some(&mut path)) as usize;
                String::from_utf16_lossy(&path[..len])
            })
            .collect();
        ReleaseStgMedium(&mut medium);
        Ok(paths)
    }

    /// Whether what is on the clipboard was cut, not copied.
    unsafe fn wants_move(held: &IDataObject) -> bool {
        let Ok(mut medium) = held.GetData(&effect_format()) else { return false };
        let effect = GlobalLock(medium.u.hGlobal).cast::<u32>();
        let cut = !effect.is_null() && effect.read_unaligned() & DROPEFFECT_MOVE.0 != 0;
        let _ = GlobalUnlock(medium.u.hGlobal);
        ReleaseStgMedium(&mut medium);
        cut
    }

    thread_local! {
        /// The menu that is open. Parts of it, such as "Send to", are only filled in when they are pointed at.
        static OPEN: RefCell<Option<IContextMenu>> = const { RefCell::new(None) };
    }

    unsafe extern "system" fn heard(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        if [WM_INITMENUPOPUP, WM_DRAWITEM, WM_MEASUREITEM, WM_MENUCHAR].contains(&message) {
            let open = OPEN.with_borrow(Clone::clone);
            if let Some(menu) = open.as_ref().and_then(|menu| menu.cast::<IContextMenu3>().ok()) {
                let mut answer = LRESULT(0);
                if menu.HandleMenuMsg2(message, w, l, Some(&mut answer)).is_ok() {
                    return answer;
                }
            } else if let Some(menu) = open.and_then(|menu| menu.cast::<IContextMenu2>().ok()) {
                if menu.HandleMenuMsg(message, w, l).is_ok() {
                    return LRESULT(0);
                }
            }
        }
        DefWindowProcW(window, message, w, l)
    }

    pub fn menu(of: &Of) -> Result<()> {
        // SAFETY: the window and the menu are made here, used on this thread only, and gone before it ends.
        unsafe {
            let ours = owner();
            let menu = menu_of(of)?;
            let popup = filled(&menu)?;
            let class = WNDCLASSW { lpfnWndProc: Some(heard), lpszClassName: w!("ReckonerShellMenu"), ..Default::default() };
            // From the second time on it is there already.
            RegisterClassW(&class);
            let window = CreateWindowExW(WS_EX_TOOLWINDOW, class.lpszClassName, None, WS_POPUP, 0, 0, 0, 0, None, None, None, None)?;
            OPEN.set(Some(menu.clone()));
            let mut at = POINT::default();
            let _ = GetCursorPos(&mut at);
            // Without this the menu would stay when the person clicks beside it.
            let _ = SetForegroundWindow(window);
            let BOOL(chosen) = TrackPopupMenuEx(popup.0, (TPM_RETURNCMD | TPM_RIGHTBUTTON).0, at.x, at.y, window, None);
            if !ours.is_invalid() {
                let _ = SetForegroundWindow(ours);
            }
            let done = if chosen > 0 { choose_command(&menu, chosen as u32 - FIRST, at, ours) } else { Ok(()) };
            OPEN.set(None);
            let _ = DestroyWindow(window);
            done
        }
    }

    unsafe fn choose_command(menu: &IContextMenu, number: u32, at: POINT, ours: HWND) -> Result<()> {
        let about = CMINVOKECOMMANDINFOEX {
            cbSize: size_of::<CMINVOKECOMMANDINFOEX>() as u32,
            fMask: UNICODE | CMIC_MASK_PTINVOKE,
            hwnd: ours,
            // A number in place of a name.
            lpVerb: PCSTR(number as usize as *const u8),
            lpVerbW: PCWSTR(number as usize as *const u16),
            nShow: SW_SHOWNORMAL.0,
            ptInvoke: at,
            ..Default::default()
        };
        unless_cancelled(menu.InvokeCommand((&raw const about).cast()))?;
        // It may have been "Copy". If there is nothing of ours on the clipboard, this does nothing.
        let _ = OleFlushClipboard();
        Ok(())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        struct Scratch(std::path::PathBuf);

        impl Scratch {
            fn new(name: &str) -> Self {
                let dir = std::env::temp_dir().join(format!("reckoner-shell-{name}-{}", std::process::id()));
                std::fs::create_dir_all(dir.join("into")).unwrap();
                std::fs::write(dir.join("a.txt"), "a").unwrap();
                std::fs::write(dir.join("b.txt"), "b").unwrap();
                Self(dir)
            }

            fn path(&self, name: &str) -> String {
                // Windows takes no others from the shell.
                self.0.join(name).to_string_lossy().replace('/', "\\")
            }
        }

        impl Drop for Scratch {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }

        /// The words of a menu, without the parts only filled in later.
        unsafe fn words(menu: HMENU) -> Vec<String> {
            use windows::Win32::UI::WindowsAndMessaging::{GetMenuItemCount, GetMenuStringW, MF_BYPOSITION};
            (0..GetMenuItemCount(Some(menu)))
                .map(|i| {
                    let mut text = [0u16; 128];
                    let len = GetMenuStringW(menu, i as u32, Some(&mut text), MF_BYPOSITION);
                    String::from_utf16_lossy(&text[..len as usize])
                })
                .filter(|text| !text.is_empty())
                .collect()
        }

        #[test]
        fn text_files_have_apps_to_open_them() {
            let dir = Scratch::new("openers");
            let path = dir.path("a.txt");
            let found = with_shell(move || openers(&path)).unwrap();
            println!("{:?}", found.iter().map(|o| (&o.name, &o.id, o.icon.len())).collect::<Vec<_>>());
            assert!(found.iter().all(|o| !o.name.contains('\\') && !o.id.is_empty()));
        }

        #[test]
        fn folders_have_apps_too_and_their_names_are_short() {
            let dir = Scratch::new("folders");
            let path = dir.path("into");
            let found = with_shell(move || openers(&path)).unwrap();
            println!("{:?}", found.iter().map(|o| (&o.name, &o.id, o.icon.len())).collect::<Vec<_>>());
            assert_eq!(short("Open Folder as WebStorm Project"), "WebStorm");
            assert_eq!(short("Open Git Ba&sh here"), "Git Bash");
            assert_eq!(short("Edit with IntelliJ IDEA"), "IntelliJ IDEA");
            assert_eq!(short("Etwas öffnen"), "Etwas öffnen");
        }

        /// The file goes to the program as one piece, whatever is in its name.
        #[test]
        fn a_program_is_started_with_the_file() {
            let dir = Scratch::new("start");
            let odd = dir.path("a & b %1 'c'.txt");
            std::fs::write(&odd, "odd").unwrap();
            let copy = dir.path("copy.txt");
            let line = format!("\"C:\\Windows\\System32\\WindowsPowerShell\\v1.0\\powershell.exe\" -NoProfile -File \"{}\" \"%1\" \"{copy}\"", dir.path("copy.ps1"));
            std::fs::write(dir.path("copy.ps1"), "Copy-Item -LiteralPath $args[0] -Destination $args[1]").unwrap();
            start(&program("x".into(), "x".into(), &line).unwrap(), &odd).unwrap();
            let made = (0..100).any(|_| {
                std::thread::sleep(std::time::Duration::from_millis(100));
                std::fs::read_to_string(&copy).is_ok_and(|text| text == "odd")
            });
            assert!(made);
            assert!(program("x".into(), "x".into(), "C:\\Windows\\explorer.exe").is_none());
        }

        #[test]
        fn windows_has_a_menu_for_files_for_several_and_for_a_folder() {
            let dir = Scratch::new("menus");
            let (a, b, folder) = (dir.path("a.txt"), dir.path("b.txt"), dir.path("into"));
            let counts = with_shell(move || unsafe {
                [Of::Items(vec![a.clone()]), Of::Items(vec![a, b]), Of::Folder(folder)]
                    .iter()
                    .map(|of| {
                        let menu = menu_of(of)?;
                        let popup = filled(&menu)?;
                        Ok(words(popup.0))
                    })
                    .collect::<Result<Vec<_>>>()
            })
            .unwrap();
            println!("{counts:#?}");
            assert!(counts.iter().all(|words| words.len() > 3));
        }

        #[test]
        fn a_shortcut_is_made() {
            let dir = Scratch::new("link");
            let a = dir.path("a.txt");
            with_shell(move || act(vec![a], "link")).unwrap();
            let links = std::fs::read_dir(&dir.0).unwrap().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "lnk")).count();
            assert_eq!(links, 1);
        }

        /// It takes the place of what is on the clipboard: `cargo test --lib clipboard -- --ignored`.
        #[test]
        #[ignore]
        fn copies_and_moves_by_the_clipboard() {
            let dir = Scratch::new("clipboard");
            let (a, b, into, here) = (dir.path("a.txt"), dir.path("b.txt"), dir.path("into"), dir.0.to_string_lossy().into_owned());
            let has = |name: &str| dir.0.join(name).exists();
            let to = into.clone();
            with_shell({ let a = a.clone(); move || act(vec![a], "copy") }).unwrap();
            assert!(with_shell(move || paste(to)).unwrap());
            assert!(has("a.txt") && has("into/a.txt"), "copied");
            assert!(with_shell(move || paste(here)).unwrap());
            let names = std::fs::read_dir(&dir.0).unwrap().count();
            assert_eq!(names, 4, "a copy beside the original");
            // From two folders at once, as after a search.
            let inner = dir.path("into/a.txt");
            std::fs::rename(&inner, dir.path("into/c.txt")).unwrap();
            std::fs::create_dir(dir.path("both")).unwrap();
            with_shell({ let (b, c) = (b.clone(), dir.path("into/c.txt")); move || act(vec![b, c], "copy") }).unwrap();
            let both = dir.path("both");
            assert!(with_shell(move || paste(both)).unwrap());
            assert!(has("both/b.txt") && has("both/c.txt") && has("b.txt"), "from two folders");
            let to = into.clone();
            with_shell(move || act(vec![b], "cut")).unwrap();
            assert!(with_shell(move || paste(to)).unwrap());
            assert!(!has("b.txt") && has("into/b.txt"), "moved");
            let to = dir.path("both");
            assert!(!with_shell(move || paste(to)).unwrap(), "only once");
        }
    }
}
