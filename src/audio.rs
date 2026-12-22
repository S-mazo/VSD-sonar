use std::ffi::c_void;
use windows::core::{GUID, HRESULT, HSTRING, Interface, PCWSTR};
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Media::Audio::{
    eCommunications, eConsole, eMultimedia, eRender, ERole, IMMDevice, IMMDeviceEnumerator,
    MMDeviceEnumerator, DEVICE_STATE_ACTIVE,
};
use windows::Win32::System::Com::StructuredStorage::PropVariantToStringAlloc;
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL,
    COINIT_MULTITHREADED, STGM_READ,
};

// Undocumented Windows IPolicyConfig interface used to set the default audio endpoint.
const CLSID_POLICY_CONFIG: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);
const IID_POLICY_CONFIG: GUID = GUID::from_u128(0xf8679f50_850a_41cf_9c72_430f290290c8);

#[repr(C)]
struct IPolicyConfigVtbl {
    query_interface: usize,
    add_ref: usize,
    release: unsafe extern "system" fn(*mut c_void) -> u32,
    get_mix_format: usize,
    get_device_format: usize,
    reset_device_format: usize,
    set_device_format: usize,
    get_processing_period: usize,
    set_processing_period: usize,
    get_share_mode: usize,
    set_share_mode: usize,
    get_property_value: usize,
    set_property_value: usize,
    set_default_endpoint:
        unsafe extern "system" fn(*mut c_void, PCWSTR, ERole) -> HRESULT,
    set_endpoint_visibility: usize,
}

#[repr(C)]
struct IPolicyConfigRaw {
    vtbl: *const IPolicyConfigVtbl,
}

struct ComGuard {
    should_uninit: bool,
}

impl ComGuard {
    fn init() -> Self {
        let hr = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        Self {
            should_uninit: hr.is_ok(),
        }
    }
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.should_uninit {
            unsafe { CoUninitialize() };
        }
    }
}

pub fn sonar_endpoint_match(channel: &str) -> Option<&'static str> {
    match channel {
        "game" => Some("SteelSeries Sonar - Gaming"),
        "chatRender" => Some("SteelSeries Sonar - Chat"),
        "media" => Some("SteelSeries Sonar - Media"),
        "aux" => Some("SteelSeries Sonar - Aux"),
        _ => None,
    }
}

pub fn channel_matches_default(channel: &str, default_name: &str) -> bool {
    if let Some(needle) = sonar_endpoint_match(channel) {
        default_name
            .to_lowercase()
            .contains(&needle.to_lowercase())
    } else {
        false
    }
}

pub fn get_default_playback_name() -> Option<String> {
    let _com = ComGuard::init();
    unsafe {
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
        let device: IMMDevice = enumerator
            .GetDefaultAudioEndpoint(eRender, eConsole)
            .ok()?;
        get_device_friendly_name(&device)
    }
}

pub fn set_default_playback_by_channel(channel: &str) -> Result<String, String> {
    let needle = sonar_endpoint_match(channel).ok_or_else(|| {
        format!("Channel '{channel}' cannot be set as default Windows playback output")
    })?;

    let _com = ComGuard::init();
    unsafe {
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                .map_err(|e| format!("CoCreateInstance(MMDeviceEnumerator) failed: {e}"))?;

        let collection = enumerator
            .EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)
            .map_err(|e| format!("EnumAudioEndpoints failed: {e}"))?;

        let count = collection
            .GetCount()
            .map_err(|e| format!("GetCount failed: {e}"))?;

        let needle_lower = needle.to_lowercase();
        let mut found: Option<(String, String)> = None;

        for i in 0..count {
            let Ok(device) = collection.Item(i) else {
                continue;
            };
            let Some(name) = get_device_friendly_name(&device) else {
                continue;
            };
            if name.to_lowercase().contains(&needle_lower) {
                let id_pwstr = device
                    .GetId()
                    .map_err(|e| format!("GetId failed: {e}"))?;
                let id = id_pwstr
                    .to_string()
                    .map_err(|e| format!("Failed to decode endpoint ID: {e}"))?;
                CoTaskMemFree(Some(id_pwstr.0 as *const c_void));
                found = Some((id, name));
                break;
            }
        }

        let (endpoint_id, endpoint_name) =
            found.ok_or_else(|| format!("Active audio endpoint matching '{needle}' not found"))?;

        set_default_endpoint_id(&endpoint_id)?;
        Ok(endpoint_name)
    }
}

unsafe fn get_device_friendly_name(device: &IMMDevice) -> Option<String> {
    let store = device.OpenPropertyStore(STGM_READ).ok()?;
    let prop = store.GetValue(&PKEY_Device_FriendlyName).ok()?;
    let pwstr = PropVariantToStringAlloc(&prop).ok()?;
    let name = pwstr.to_string().ok();
    CoTaskMemFree(Some(pwstr.0 as *const c_void));
    name
}

unsafe fn set_default_endpoint_id(endpoint_id: &str) -> Result<(), String> {
    let mut raw_ptr: *mut c_void = std::ptr::null_mut();
    let hr = windows::Win32::System::Com::CoCreateInstance(
        &CLSID_POLICY_CONFIG,
        None,
        CLSCTX_ALL,
    );
    // Use raw COM activation via windows::core::Interface-less call
    let hr_result = hr.and_then(|obj: windows::core::IUnknown| {
        let mut iface: *mut c_void = std::ptr::null_mut();
        let qi_hr = obj.query(&IID_POLICY_CONFIG, &mut iface);
        if qi_hr.is_err() || iface.is_null() {
            Err(windows::core::Error::from_hresult(qi_hr))
        } else {
            raw_ptr = iface;
            Ok(())
        }
    });

    if let Err(e) = hr_result {
        return Err(format!("Failed to acquire IPolicyConfig: {e}"));
    }

    let policy = raw_ptr as *mut IPolicyConfigRaw;
    let vtbl = (*policy).vtbl;
    let id_wide = HSTRING::from(endpoint_id);
    let pcwstr = PCWSTR::from_raw(id_wide.as_ptr());

    let mut first_err: Option<HRESULT> = None;
    for role in [eConsole, eMultimedia, eCommunications] {
        let r = ((*vtbl).set_default_endpoint)(raw_ptr, pcwstr, role);
        if r.is_err() && first_err.is_none() {
            first_err = Some(r);
        }
    }

    ((*vtbl).release)(raw_ptr);

    if let Some(err) = first_err {
        return Err(format!("SetDefaultEndpoint failed with HRESULT 0x{:08X}", err.0 as u32));
    }

    Ok(())
}
