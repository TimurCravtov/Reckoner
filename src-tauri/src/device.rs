//! The controls of the computer that the island has: Wi-Fi, Bluetooth, sound, the microphone and the screen's brightness.

use serde::Serialize;

/// Something that is on or off, with what there is to say about it.
#[derive(Serialize, Debug)]
pub struct Switch {
    on: bool,
    /// The network it is connected to.
    name: String,
}

#[derive(Serialize, Debug)]
pub struct Output {
    id: String,
    name: String,
    /// The one that sound comes out of.
    current: bool,
}

/// None for what this computer does not have.
#[derive(Serialize, Default, Debug)]
pub struct Device {
    wifi: Option<Switch>,
    bluetooth: Option<Switch>,
    /// All of these are from 0 to 100.
    volume: Option<u32>,
    muted: bool,
    outputs: Vec<Output>,
    /// Whether it hears anything.
    microphone: Option<bool>,
    brightness: Option<u32>,
    battery: Option<u32>,
    charging: bool,
}

#[tauri::command(async)]
pub fn device_look() -> Device {
    #[cfg(windows)]
    return windows_side::look();
    #[cfg(not(windows))]
    Device::default()
}

/// `what` is "wifi", "bluetooth", "microphone" or "muted", for which `to` is 0 or 1, or "volume" or "brightness", for
/// which it is up to 100.
#[tauri::command(async)]
pub fn device_set(what: String, to: u32) -> Result<(), String> {
    #[cfg(windows)]
    return windows_side::set(&what, to.min(100)).map_err(|e| format!("Windows did not allow it: {}", e.message()));
    #[cfg(not(windows))]
    Err(format!("Cannot set {what} to {to} here."))
}

/// Sends sound to another output, for all apps.
#[tauri::command(async)]
pub fn device_output(id: String) -> Result<(), String> {
    #[cfg(windows)]
    return windows_side::use_output(&id).map_err(|e| format!("Cannot switch the sound: {}", e.message()));
    #[cfg(not(windows))]
    Err(format!("Cannot switch to {id} here."))
}

/// Windows' own page for one of them, where a network or a headset is chosen.
#[tauri::command(async)]
pub fn device_settings(app: tauri::AppHandle, what: String) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    let page = match what.as_str() {
        "wifi" => "ms-availablenetworks:",
        "bluetooth" => "ms-settings:bluetooth",
        _ => "ms-settings:sound",
    };
    app.opener().open_url(page, None::<&str>).map_err(|e| format!("Cannot open the settings: {e}"))
}

#[cfg(windows)]
mod windows_side {
    use std::ffi::c_void;
    use std::sync::Once;

    use windows::Devices::Radios::{Radio, RadioAccessStatus, RadioKind, RadioState};
    use windows::Networking::Connectivity::{NetworkConnectivityLevel, NetworkInformation};
    use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
    use windows::Win32::Foundation::{CloseHandle, E_ACCESSDENIED, E_INVALIDARG, GENERIC_READ, GENERIC_WRITE, HANDLE};
    use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
    use windows::Win32::Media::Audio::{
        DEVICE_STATE_ACTIVE, EDataFlow, ERole, IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator, eCapture, eCommunications, eConsole, eMultimedia, eRender,
    };
    use windows::Win32::Storage::FileSystem::{CreateFileW, FILE_FLAGS_AND_ATTRIBUTES, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING};
    use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance, CoIncrementMTAUsage, CoTaskMemFree, STGM_READ};
    use windows::Win32::System::IO::DeviceIoControl;
    use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    use windows::core::{GUID, HRESULT, HSTRING, IUnknown, Interface, PCWSTR, Result, w};

    use super::{Device, Output, Switch};

    pub fn look() -> Device {
        let mut device = Device::default();
        for radio in radios().unwrap_or_default() {
            let (Ok(kind), Ok(state)) = (radio.Kind(), radio.State()) else { continue };
            let on = state == RadioState::On;
            if kind == RadioKind::WiFi {
                device.wifi = Some(Switch { on, name: if on { network().unwrap_or_default() } else { String::new() } });
            } else if kind == RadioKind::Bluetooth {
                device.bluetooth = Some(Switch { on, name: String::new() });
            }
        }
        if let Ok(speaker) = volume_of(eRender) {
            // SAFETY: plain calls on an object that is there.
            unsafe {
                device.volume = speaker.GetMasterVolumeLevelScalar().ok().map(|v| (v * 100.0).round() as u32);
                device.muted = speaker.GetMute().is_ok_and(|m| m.as_bool());
            }
        }
        device.outputs = outputs().unwrap_or_default();
        // SAFETY: as above.
        device.microphone = volume_of(eCapture).and_then(|m| unsafe { m.GetMute() }).ok().map(|m| !m.as_bool());
        device.brightness = brightness().ok();
        let mut power = SYSTEM_POWER_STATUS::default();
        // SAFETY: it only fills `power` in.
        const NONE: u8 = 128;
        if unsafe { GetSystemPowerStatus(&mut power) }.is_ok() && power.BatteryFlag & NONE == 0 && power.BatteryLifePercent <= 100 {
            device.battery = Some(power.BatteryLifePercent.into());
            device.charging = power.ACLineStatus == 1;
        }
        device
    }

    pub fn set(what: &str, to: u32) -> Result<()> {
        // SAFETY: plain calls on objects that are there.
        unsafe {
            match what {
                "wifi" => turn(RadioKind::WiFi, to > 0),
                "bluetooth" => turn(RadioKind::Bluetooth, to > 0),
                "volume" => volume_of(eRender)?.SetMasterVolumeLevelScalar(to as f32 / 100.0, std::ptr::null()),
                "muted" => volume_of(eRender)?.SetMute(to > 0, std::ptr::null()),
                "microphone" => volume_of(eCapture)?.SetMute(to == 0, std::ptr::null()),
                "brightness" => set_brightness(to as u8),
                _ => Err(E_INVALIDARG.into()),
            }
        }
    }

    fn radios() -> Result<Vec<Radio>> {
        Ok(Radio::GetRadiosAsync()?.join()?.into_iter().collect())
    }

    fn turn(kind: RadioKind, on: bool) -> Result<()> {
        if Radio::RequestAccessAsync()?.join()? != RadioAccessStatus::Allowed {
            return Err(E_ACCESSDENIED.into());
        }
        for radio in radios()?.into_iter().filter(|r| r.Kind().is_ok_and(|k| k == kind)) {
            let answer = radio.SetStateAsync(if on { RadioState::On } else { RadioState::Off })?.join()?;
            if answer != RadioAccessStatus::Allowed {
                return Err(E_ACCESSDENIED.into());
            }
        }
        Ok(())
    }

    /// The Wi-Fi network that is connected.
    fn network() -> Option<String> {
        let profiles = NetworkInformation::GetConnectionProfiles().ok()?;
        let connected = profiles.into_iter().find(|p| {
            p.IsWlanConnectionProfile().unwrap_or(false) && p.GetNetworkConnectivityLevel().is_ok_and(|l| l != NetworkConnectivityLevel::None)
        });
        Some(connected?.ProfileName().ok()?.to_string())
    }

    fn devices() -> Result<IMMDeviceEnumerator> {
        static READY: Once = Once::new();
        // SAFETY: plain calls. The threads these run on have set up nothing of their own.
        unsafe {
            READY.call_once(|| {
                let _ = CoIncrementMTAUsage();
            });
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
        }
    }

    /// The volume of the speakers or the microphone in use.
    fn volume_of(way: EDataFlow) -> Result<IAudioEndpointVolume> {
        // SAFETY: plain calls.
        unsafe { devices()?.GetDefaultAudioEndpoint(way, eConsole)?.Activate(CLSCTX_ALL, None) }
    }

    fn id_of(device: &IMMDevice) -> Result<String> {
        // SAFETY: the text is ours to give back once it is copied.
        unsafe {
            let id = device.GetId()?;
            let text = id.to_string();
            CoTaskMemFree(Some(id.0 as *const c_void));
            text.map_err(|_| E_INVALIDARG.into())
        }
    }

    fn outputs() -> Result<Vec<Output>> {
        let devices = devices()?;
        // SAFETY: plain calls.
        unsafe {
            let current = devices.GetDefaultAudioEndpoint(eRender, eConsole).and_then(|d| id_of(&d)).unwrap_or_default();
            let all = devices.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
            let mut found = Vec::new();
            for i in 0..all.GetCount()? {
                let device = all.Item(i)?;
                let id = id_of(&device)?;
                let name = device.OpenPropertyStore(STGM_READ)?.GetValue(&PKEY_Device_FriendlyName)?.to_string();
                found.push(Output { current: id == current, id, name });
            }
            Ok(found)
        }
    }

    /// Windows has no official way for an app to do this. All apps that switch the sound use this one, which has been the
    /// same since Windows 7: the 14th function of an object it keeps for its own settings.
    pub fn use_output(id: &str) -> Result<()> {
        const POLICY: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);
        const POLICY_CONFIG: GUID = GUID::from_u128(0xf8679f50_850a_41cf_9c72_430f290290c8);
        const SET_DEFAULT: usize = 13;
        // Only one that is there, as it takes anything.
        if !outputs()?.iter().any(|o| o.id == id) {
            return Err(E_INVALIDARG.into());
        }
        let id = HSTRING::from(id);
        // SAFETY: the object says itself that it is the one these numbers belong to, or there is no object.
        unsafe {
            let object: IUnknown = CoCreateInstance(&POLICY, None, CLSCTX_ALL)?;
            let mut config: *mut c_void = std::ptr::null_mut();
            object.query(&POLICY_CONFIG, &mut config).ok()?;
            let config = IUnknown::from_raw(config);
            let functions = *(config.as_raw() as *const *const *const c_void);
            type SetDefault = unsafe extern "system" fn(*mut c_void, PCWSTR, ERole) -> HRESULT;
            let set: SetDefault = std::mem::transmute(*functions.add(SET_DEFAULT));
            for role in [eConsole, eMultimedia, eCommunications] {
                set(config.as_raw(), PCWSTR(id.as_ptr()), role).ok()?;
            }
        }
        Ok(())
    }

    /// The screen that is built in. Others have no common way to be asked.
    struct Lcd(HANDLE);

    impl Lcd {
        fn open() -> Result<Self> {
            // SAFETY: a plain call.
            let handle = unsafe {
                CreateFileW(
                    w!(r"\\.\LCD"),
                    (GENERIC_READ | GENERIC_WRITE).0,
                    FILE_SHARE_READ | FILE_SHARE_WRITE,
                    None,
                    OPEN_EXISTING,
                    FILE_FLAGS_AND_ATTRIBUTES(0),
                    None,
                )
            };
            Ok(Self(handle?))
        }
    }

    impl Drop for Lcd {
        fn drop(&mut self) {
            // SAFETY: it was opened, and is closed once.
            let _ = unsafe { CloseHandle(self.0) };
        }
    }

    /// 1 is on battery, 2 plugged in, 3 both. Then the level for each.
    type Levels = [u8; 3];

    fn brightness() -> Result<u32> {
        const QUERY: u32 = 0x230498;
        let (lcd, mut levels, mut got) = (Lcd::open()?, Levels::default(), 0);
        // SAFETY: it fills in `levels`, and is told how long that is.
        unsafe { DeviceIoControl(lcd.0, QUERY, None, 0, Some(levels.as_mut_ptr().cast()), 3, Some(&mut got), None)? };
        Ok(if levels[0] == 1 { levels[2] } else { levels[1] }.into())
    }

    fn set_brightness(to: u8) -> Result<()> {
        const SUPPORTED: u32 = 0x230494;
        const SET: u32 = 0x23049c;
        let (lcd, mut known, mut got) = (Lcd::open()?, [0u8; 256], 0);
        // SAFETY: as above.
        unsafe {
            DeviceIoControl(lcd.0, SUPPORTED, None, 0, Some(known.as_mut_ptr().cast()), 256, Some(&mut got), None)?;
            // Some screens have only a few levels.
            let level = known[..got as usize].iter().copied().min_by_key(|l| l.abs_diff(to)).unwrap_or(to);
            let levels: Levels = [3, level, level];
            DeviceIoControl(lcd.0, SET, Some(levels.as_ptr().cast()), 3, None, 0, Some(&mut got), None)
        }
    }
}
