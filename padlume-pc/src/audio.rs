use serde::Serialize;
use windows::core::{interface, IUnknown, IUnknown_Vtbl, GUID, HRESULT, PCWSTR, PWSTR};
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{
    eCommunications, eConsole, eMultimedia, eRender, IMMDevice, IMMDeviceEnumerator,
    MMDeviceEnumerator, DEVICE_STATE_ACTIVE, ERole,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_ALL, COINIT_MULTITHREADED, STGM_READ,
};
use windows::Win32::UI::Shell::PropertiesSystem::PROPERTYKEY;

#[derive(Serialize)]
pub struct AudioDevice {
    pub id: String,
    pub name: String,
    pub is_default: bool,
}

// PKEY_Device_FriendlyName: {a45c254e-df1c-4efd-8020-67d146a850e0}, pid 14
const PKEY_DEVICE_FRIENDLY_NAME: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID::from_u128(0xa45c254e_df1c_4efd_8020_67d146a850e0),
    pid: 14,
};

// Undocumented IPolicyConfig COM interface used by Windows audio switchers
const CLSID_POLICY_CONFIG_CLIENT: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);

#[interface("f8679f50-850a-41cf-9c72-430f290290c8")]
unsafe trait IPolicyConfig: IUnknown {
    fn get_mix_format(&self, _pwstr_device_id: PCWSTR, _pp_format: *mut *mut u8) -> HRESULT;
    fn get_device_format(&self, _pwstr_device_id: PCWSTR, _b_default: i32, _pp_format: *mut *mut u8) -> HRESULT;
    fn reset_device_format(&self, _pwstr_device_id: PCWSTR) -> HRESULT;
    fn set_device_format(&self, _pwstr_device_id: PCWSTR, _p_endpoint_format: *const u8, _p_mix_format: *const u8) -> HRESULT;
    fn get_processing_period(&self, _pwstr_device_id: PCWSTR, _b_default: i32, _pmft_default: *mut i64, _pmft_minimum: *mut i64) -> HRESULT;
    fn set_processing_period(&self, _pwstr_device_id: PCWSTR, _pmft_period: *const i64) -> HRESULT;
    fn get_share_mode(&self, _pwstr_device_id: PCWSTR, _p_mode: *mut u8) -> HRESULT;
    fn set_share_mode(&self, _pwstr_device_id: PCWSTR, _p_mode: *const u8) -> HRESULT;
    fn get_property_value(&self, _pwstr_device_id: PCWSTR, _b_fx_store: i32, _key: *const PROPERTYKEY, _pv: *mut u8) -> HRESULT;
    fn set_property_value(&self, _pwstr_device_id: PCWSTR, _b_fx_store: i32, _key: *const PROPERTYKEY, _pv: *const u8) -> HRESULT;
    fn set_default_endpoint(&self, pwstr_device_id: PCWSTR, role: ERole) -> HRESULT;
}

fn pwstr_to_string(pwstr: PWSTR) -> String {
    if pwstr.is_null() {
        return String::new();
    }
    unsafe {
        let len = (0..).take_while(|&i| *pwstr.0.add(i) != 0).count();
        let slice = std::slice::from_raw_parts(pwstr.0, len);
        String::from_utf16_lossy(slice)
    }
}

pub fn list_audio_devices() -> Vec<AudioDevice> {
    let mut devices = Vec::new();
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let Ok(enumerator): Result<IMMDeviceEnumerator, _> =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
        else {
            return devices;
        };

        let default_id = enumerator
            .GetDefaultAudioEndpoint(eRender, eConsole)
            .ok()
            .and_then(|d| d.GetId().ok())
            .map(|id| {
                let s = pwstr_to_string(id);
                CoTaskMemFree(Some(id.0 as *const _));
                s
            })
            .unwrap_or_default();

        let Ok(collection) = enumerator.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE) else {
            return devices;
        };

        let count = collection.GetCount().unwrap_or(0);
        for i in 0..count {
            let Ok(device): Result<IMMDevice, _> = collection.Item(i) else {
                continue;
            };
            let Ok(id_pwstr) = device.GetId() else {
                continue;
            };
            let id = pwstr_to_string(id_pwstr);
            CoTaskMemFree(Some(id_pwstr.0 as *const _));

            let name = device
                .OpenPropertyStore(STGM_READ)
                .ok()
                .and_then(|store| store.GetValue(&PKEY_DEVICE_FRIENDLY_NAME).ok())
                .map(|prop| prop.to_string())
                .unwrap_or_else(|| id.clone());

            devices.push(AudioDevice {
                is_default: id == default_id,
                id,
                name,
            });
        }
    }
    devices
}

pub fn set_default_audio_device(target: &str) -> Result<(), String> {
    let devices = list_audio_devices();
    let matched = devices
        .iter()
        .find(|d| d.id == target || d.name.eq_ignore_ascii_case(target))
        .ok_or_else(|| format!("Audio device not found: {}", target))?;

    let wide_id: Vec<u16> = matched.id.encode_utf16().chain(std::iter::once(0)).collect();

    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let policy: IPolicyConfig = CoCreateInstance(&CLSID_POLICY_CONFIG_CLIENT, None, CLSCTX_ALL)
            .map_err(|e| format!("CoCreateInstance IPolicyConfig failed: {}", e))?;

        for role in [eConsole, eMultimedia, eCommunications] {
            let hr = policy.set_default_endpoint(PCWSTR(wide_id.as_ptr()), role);
            if hr.is_err() {
                return Err(format!("SetDefaultEndpoint failed: {:?}", hr));
            }
        }
    }
    println!("Switched default audio output to: {}", matched.name);
    Ok(())
}

pub fn set_master_volume(level_0_to_1: f32) -> Result<(), String> {
    let clamped = level_0_to_1.clamp(0.0, 1.0);
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                .map_err(|e| format!("CoCreateInstance MMDeviceEnumerator failed: {}", e))?;
        let device = enumerator
            .GetDefaultAudioEndpoint(eRender, eConsole)
            .map_err(|e| format!("GetDefaultAudioEndpoint failed: {}", e))?;
        let endpoint_vol: IAudioEndpointVolume = device
            .Activate(CLSCTX_ALL, None)
            .map_err(|e| format!("Activate IAudioEndpointVolume failed: {}", e))?;
        endpoint_vol
            .SetMasterVolumeLevelScalar(clamped, std::ptr::null())
            .map_err(|e| format!("SetMasterVolumeLevelScalar failed: {}", e))?;
    }
    Ok(())
}

pub fn get_master_volume() -> Option<u8> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
        let device = enumerator.GetDefaultAudioEndpoint(eRender, eConsole).ok()?;
        let endpoint_vol: IAudioEndpointVolume = device.Activate(CLSCTX_ALL, None).ok()?;
        let scalar = endpoint_vol.GetMasterVolumeLevelScalar().ok()?;
        Some((scalar * 100.0).round().clamp(0.0, 100.0) as u8)
    }
}

pub fn toggle_master_mute() -> Result<(), String> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                .map_err(|e| format!("CoCreateInstance MMDeviceEnumerator failed: {}", e))?;
        let device = enumerator
            .GetDefaultAudioEndpoint(eRender, eConsole)
            .map_err(|e| format!("GetDefaultAudioEndpoint failed: {}", e))?;
        let endpoint_vol: IAudioEndpointVolume = device
            .Activate(CLSCTX_ALL, None)
            .map_err(|e| format!("Activate IAudioEndpointVolume failed: {}", e))?;
        let muted = endpoint_vol.GetMute().unwrap_or_default().as_bool();
        endpoint_vol
            .SetMute(!muted, std::ptr::null())
            .map_err(|e| format!("SetMute failed: {}", e))?;
    }
    Ok(())
}
