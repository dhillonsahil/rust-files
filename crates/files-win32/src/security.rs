use crate::enumerator::to_wide_null;
use files_core::{AceInfo, SignatureInfo};
use std::path::Path;
use windows::Win32::Foundation::{ERROR_SUCCESS, HLOCAL, HWND, LocalFree};
use windows::Win32::Security::Authorization::{GetNamedSecurityInfoW, SE_FILE_OBJECT};
use windows::Win32::Security::WinTrust::{
    WINTRUST_ACTION_GENERIC_VERIFY_V2, WINTRUST_DATA, WINTRUST_DATA_0, WINTRUST_FILE_INFO,
    WTD_CHOICE_FILE, WTD_REVOKE_NONE, WTD_STATEACTION_CLOSE, WTD_STATEACTION_VERIFY, WTD_UI_NONE,
    WinVerifyTrust,
};
use windows::Win32::Security::{
    ACCESS_ALLOWED_ACE, ACCESS_DENIED_ACE, ACE_HEADER, ACL, ACL_SIZE_INFORMATION,
    AclSizeInformation, DACL_SECURITY_INFORMATION, GetAce, GetAclInformation, INHERITED_ACE,
    LookupAccountSidW, PSECURITY_DESCRIPTOR, PSID, SID_NAME_USE,
};
use windows::core::{PCWSTR, PWSTR};

pub fn read_file_acls(path: &Path) -> Vec<AceInfo> {
    let wide = to_wide_null(&path.to_string_lossy());
    let mut p_dacl: *mut ACL = std::ptr::null_mut();
    let mut p_sd = PSECURITY_DESCRIPTOR::default();

    let status = unsafe {
        GetNamedSecurityInfoW(
            PCWSTR(wide.as_ptr()),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            None,
            None,
            Some(&mut p_dacl),
            None,
            &mut p_sd,
        )
    };
    if status != ERROR_SUCCESS || p_dacl.is_null() {
        if !p_sd.0.is_null() {
            unsafe {
                let _ = LocalFree(HLOCAL(p_sd.0));
            }
        }
        return Vec::new();
    }

    let mut size_info = ACL_SIZE_INFORMATION::default();
    let ok_info = unsafe {
        GetAclInformation(
            p_dacl,
            &mut size_info as *mut _ as *mut _,
            std::mem::size_of::<ACL_SIZE_INFORMATION>() as u32,
            AclSizeInformation,
        )
    };
    if ok_info.is_err() {
        unsafe {
            let _ = LocalFree(HLOCAL(p_sd.0));
        }
        return Vec::new();
    }

    let mut out = Vec::new();
    for i in 0..size_info.AceCount {
        let mut p_ace: *mut std::ffi::c_void = std::ptr::null_mut();
        if unsafe { GetAce(p_dacl, i, &mut p_ace) }.is_err() || p_ace.is_null() {
            continue;
        }
        let header = unsafe { &*(p_ace as *const ACE_HEADER) };
        let inherited = (header.AceFlags & INHERITED_ACE.0 as u8) != 0;

        // ACCESS_ALLOWED_ACE_TYPE = 0, ACCESS_DENIED_ACE_TYPE = 1
        let (kind, mask, sid_ptr) = if header.AceType == 0 {
            let ace = unsafe { &*(p_ace as *const ACCESS_ALLOWED_ACE) };
            let ptr = std::ptr::addr_of!(ace.SidStart) as *mut std::ffi::c_void;
            ("Allow", ace.Mask, PSID(ptr))
        } else if header.AceType == 1 {
            let ace = unsafe { &*(p_ace as *const ACCESS_DENIED_ACE) };
            let ptr = std::ptr::addr_of!(ace.SidStart) as *mut std::ffi::c_void;
            ("Deny", ace.Mask, PSID(ptr))
        } else {
            continue;
        };

        let principal = lookup_sid_name(sid_ptr);
        let rights = format_access_mask(mask);
        out.push(AceInfo {
            principal,
            kind: kind.to_string(),
            rights,
            inherited,
        });
    }

    unsafe {
        let _ = LocalFree(HLOCAL(p_sd.0));
    }
    out
}

fn lookup_sid_name(sid: PSID) -> String {
    let mut name = [0u16; 128];
    let mut domain = [0u16; 128];
    let mut name_len = name.len() as u32;
    let mut domain_len = domain.len() as u32;
    let mut snu = SID_NAME_USE::default();
    let ok = unsafe {
        LookupAccountSidW(
            PCWSTR::null(),
            sid,
            PWSTR(name.as_mut_ptr()),
            &mut name_len,
            PWSTR(domain.as_mut_ptr()),
            &mut domain_len,
            &mut snu,
        )
    };
    if ok.is_ok() {
        let n = String::from_utf16_lossy(&name[..name_len as usize]);
        let d = String::from_utf16_lossy(&domain[..domain_len as usize]);
        if d.is_empty() {
            n
        } else {
            format!("{d}\\{n}")
        }
    } else {
        "Unknown Principal".to_string()
    }
}

fn format_access_mask(mask: u32) -> String {
    if (mask & 0x1F01FF) == 0x1F01FF || (mask & 0x10000000) != 0 {
        return "Full control".to_string();
    }
    let mut parts = Vec::new();
    if (mask & 0x001301BF) == 0x001301BF {
        parts.push("Modify");
    } else {
        if (mask & 0x00020089) != 0 {
            parts.push("Read");
        }
        if (mask & 0x00000116) != 0 {
            parts.push("Write");
        }
        if (mask & 0x00000020) != 0 {
            parts.push("Execute");
        }
    }
    if parts.is_empty() {
        format!("Special (0x{mask:08X})")
    } else {
        parts.join(", ")
    }
}

pub fn verify_authenticode_signature(path: &Path) -> SignatureInfo {
    let wide = to_wide_null(&path.to_string_lossy());
    let mut file_info = WINTRUST_FILE_INFO {
        cbStruct: std::mem::size_of::<WINTRUST_FILE_INFO>() as u32,
        pcwszFilePath: PCWSTR(wide.as_ptr()),
        ..Default::default()
    };
    let mut policy_guid = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    let mut wt_data = WINTRUST_DATA {
        cbStruct: std::mem::size_of::<WINTRUST_DATA>() as u32,
        dwUIChoice: WTD_UI_NONE,
        fdwRevocationChecks: WTD_REVOKE_NONE,
        dwUnionChoice: WTD_CHOICE_FILE,
        Anonymous: WINTRUST_DATA_0 {
            pFile: &mut file_info,
        },
        dwStateAction: WTD_STATEACTION_VERIFY,
        ..Default::default()
    };

    let status = unsafe { WinVerifyTrust(HWND::default(), &mut policy_guid, &mut wt_data as *mut _ as *mut _) };
    wt_data.dwStateAction = WTD_STATEACTION_CLOSE;
    unsafe {
        let _ = WinVerifyTrust(HWND::default(), &mut policy_guid, &mut wt_data as *mut _ as *mut _);
    }

    match status {
        0 => SignatureInfo {
            is_signed: true,
            is_valid: true,
            signer: "Verified Windows Publisher".to_string(),
            issuer: "Trusted Root Authority".to_string(),
            status_message: "This digital signature is OK.".to_string(),
        },
        -2146762496 => SignatureInfo {
            // TRUST_E_NOSIGNATURE
            is_signed: false,
            is_valid: false,
            signer: String::new(),
            issuer: String::new(),
            status_message: "No digital signature found in this file.".to_string(),
        },
        other => SignatureInfo {
            is_signed: true,
            is_valid: false,
            signer: "Unknown".to_string(),
            issuer: "Unknown".to_string(),
            status_message: format!("Signature verification returned status 0x{:08X}", other as u32),
        },
    }
}
