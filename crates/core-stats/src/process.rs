//! Vérification légère de la présence d'un processus Java encore vivant.
//! Utilisée pour préserver les sessions et empêcher un double lancement
//! lorsqu'un jeu tourne déjà après la fermeture du launcher.

/// Renvoie vrai si un processus avec cet identifiant existe encore.
pub fn is_process_alive(pid: u32) -> bool {
    if pid == 0 {
        return false;
    }
    platform::is_process_alive(pid)
}

#[cfg(windows)]
mod platform {
    use core::ffi::c_void;

    #[link(name = "kernel32")]
    extern "system" {
        fn OpenProcess(
            desired_access: u32,
            inherit_handle: i32,
            process_id: u32,
        ) -> *mut c_void;
        fn GetExitCodeProcess(process_handle: *mut c_void, exit_code: *mut u32) -> i32;
        fn CloseHandle(handle: *mut c_void) -> i32;
    }

    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    const STILL_ACTIVE: u32 = 259;

    pub fn is_process_alive(pid: u32) -> bool {
        // SAFETY: handles returned by OpenProcess are checked for null and are
        // closed before returning. Both out parameters are valid stack values.
        unsafe {
            let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if handle.is_null() {
                return false;
            }
            let mut exit_code: u32 = 0;
            let ok = GetExitCodeProcess(handle, &mut exit_code) != 0;
            CloseHandle(handle);
            ok && exit_code == STILL_ACTIVE
        }
    }
}

#[cfg(unix)]
mod platform {
    use std::process::{Command, Stdio};

    pub fn is_process_alive(pid: u32) -> bool {
        let proc_root = std::path::Path::new("/proc");
        if proc_root.is_dir() {
            return proc_root.join(pid.to_string()).exists();
        }
        // macOS et BSD n'ont pas /proc : `kill -0` vérifie l'existence du
        // processus sans lui envoyer de signal.
        Command::new("kill")
            .args(["-0", &pid.to_string()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|status| status.success())
            .unwrap_or(false)
    }
}

#[cfg(not(any(windows, unix)))]
mod platform {
    pub fn is_process_alive(_pid: u32) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_and_missing_pids_are_not_alive() {
        assert!(!is_process_alive(0));
        assert!(!is_process_alive(u32::MAX - 1));
    }

    #[test]
    fn the_current_process_is_alive() {
        assert!(is_process_alive(std::process::id()));
    }
}
