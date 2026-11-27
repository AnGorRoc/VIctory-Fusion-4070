//! A hard ceiling on this process's working set (`VICTORY_WORKING_SET_MB`;
//! unset or 0, the default: none).
//!
//! Ported from Vice-Tay `53dc899` (16 GB NVIDIA laptop preset, GPL-3.0-or-later).

/// The ceiling asked for, in bytes: `VICTORY_WORKING_SET_MB`, from 1,024 MB up;
/// `None` for none (unset, 0, or not a number).
pub fn asked() -> Option<u64> {
    let spec = std::env::var("VICTORY_WORKING_SET_MB").ok()?;
    let ceiling = parse_mb(&spec);
    if ceiling.is_none() && spec.trim() != "0" {
        eprintln!(
            "VIctory: VICTORY_WORKING_SET_MB={spec}: expected megabytes, 1024 or more (0: none)"
        );
    }
    ceiling
}

pub fn parse_mb(spec: &str) -> Option<u64> {
    let mb: u64 = spec.trim().parse().ok()?;
    if mb < 1024 {
        return None;
    }
    let bytes = mb.checked_mul(1 << 20)?;
    usize::try_from(bytes).ok()?;
    Some(bytes)
}

#[cfg(windows)]
pub fn apply_asked() {
    use windows_sys::Win32::System::Memory::{
        QUOTA_LIMITS_HARDWS_MAX_ENABLE, QUOTA_LIMITS_HARDWS_MIN_DISABLE, SetProcessWorkingSetSizeEx,
    };
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    let Some(ceiling) = asked() else {
        return;
    };
    const FLOOR: usize = 64 << 20;
    // SAFETY: the pseudo-handle of this process, which needs no closing.
    let set = unsafe {
        SetProcessWorkingSetSizeEx(
            GetCurrentProcess(),
            FLOOR,
            ceiling as usize,
            QUOTA_LIMITS_HARDWS_MAX_ENABLE | QUOTA_LIMITS_HARDWS_MIN_DISABLE,
        )
    } != 0;
    let error = if set {
        0
    } else {
        std::io::Error::last_os_error().raw_os_error().unwrap_or(0)
    };
    tracing::info!(
        ceiling_mb = ceiling >> 20,
        set,
        error,
        "working set ceiling (VICTORY_WORKING_SET_MB): past it Windows trims the game's own pages"
    );
    eprintln!(
        "VIctory: working set ceiling {} MB: {}",
        ceiling >> 20,
        if set {
            "set".to_string()
        } else {
            format!("not set (error {error})")
        }
    );
}
