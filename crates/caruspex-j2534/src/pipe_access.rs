//! Who may open a named pipe of Caruspex. Without a list of its own a pipe
//! gets the default of Windows: full access for the user, the administrators
//! and the system, and read access for Everyone and the anonymous account.
//! <https://learn.microsoft.com/windows/win32/ipc/named-pipe-security-and-access-rights>
#![allow(unsafe_code)]

use std::ffi::c_void;
use std::io;

const TOKEN_QUERY: u32 = 0x8;
/// `TokenUser` of TOKEN_INFORMATION_CLASS.
const TOKEN_USER: i32 = 1;
const SDDL_REVISION_1: u32 = 1;

/// SECURITY_ATTRIBUTES.
#[repr(C)]
struct SecurityAttributes {
    length: u32,
    descriptor: *mut c_void,
    inherit: i32,
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetCurrentProcess() -> *mut c_void;
    fn CloseHandle(handle: *mut c_void) -> i32;
    fn LocalFree(memory: *mut c_void) -> *mut c_void;
}

#[link(name = "advapi32")]
unsafe extern "system" {
    fn OpenProcessToken(process: *mut c_void, access: u32, token: *mut *mut c_void) -> i32;
    fn GetTokenInformation(
        token: *mut c_void,
        class: i32,
        buffer: *mut c_void,
        size: u32,
        needed: *mut u32,
    ) -> i32;
    fn ConvertSidToStringSidW(sid: *mut c_void, text: *mut *mut u16) -> i32;
    fn ConvertStringSecurityDescriptorToSecurityDescriptorW(
        text: *const u16,
        revision: u32,
        descriptor: *mut *mut c_void,
        size: *mut u32,
    ) -> i32;
}

/// The security attributes of a pipe that only the user running this program
/// can open. Not even a program in a sandbox of the same user (low integrity
/// level) gets in: neither writing nor reading.
pub struct OnlyThisUser {
    attributes: SecurityAttributes,
}

impl OnlyThisUser {
    pub fn new() -> io::Result<Self> {
        Self::from_text(&description(&user_sid()?))
    }

    /// For the last argument of CreateNamedPipeW; valid as long as `self`.
    pub fn as_ptr(&self) -> *const c_void {
        (&raw const self.attributes).cast()
    }

    fn from_text(text: &str) -> io::Result<Self> {
        let wide: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
        let mut descriptor = std::ptr::null_mut();
        // SAFETY: a terminated text and a place for the result, which is
        // freed in drop.
        let ok = unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                wide.as_ptr(),
                SDDL_REVISION_1,
                &mut descriptor,
                std::ptr::null_mut(),
            )
        };
        if ok == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(Self {
            attributes: SecurityAttributes {
                length: size_of::<SecurityAttributes>() as u32,
                descriptor,
                inherit: 0,
            },
        })
    }
}

impl Drop for OnlyThisUser {
    fn drop(&mut self) {
        // SAFETY: allocated by the conversion in from_text, freed once.
        unsafe { LocalFree(self.attributes.descriptor) };
    }
}

/// The user as the owner (started as administrator it would be the group of
/// the administrators), full access for the user alone, nothing inherited,
/// and closed in both directions for programs below the medium level.
fn description(sid: &str) -> String {
    format!("O:{sid}D:P(A;;GA;;;{sid})S:(ML;;NWNR;;;ME)")
}

/// The security identifier of the user this program runs as (S-1-5-21-...).
fn user_sid() -> io::Result<String> {
    let mut token = std::ptr::null_mut();
    // SAFETY: the pseudo handle of this process and a place for the token.
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) } == 0 {
        return Err(io::Error::last_os_error());
    }
    // TOKEN_USER (a pointer and a number) and behind it the identifier, at
    // most 68 bytes. u64, so the pointer in front is aligned.
    let mut user = [0u64; 16];
    let mut needed = 0;
    // SAFETY: a valid token and a buffer of the size given.
    let ok = unsafe {
        GetTokenInformation(
            token,
            TOKEN_USER,
            user.as_mut_ptr().cast(),
            size_of_val(&user) as u32,
            &mut needed,
        )
    };
    let error = io::Error::last_os_error();
    // SAFETY: the token is ours and not used again.
    unsafe { CloseHandle(token) };
    if ok == 0 {
        return Err(error);
    }
    let mut text = std::ptr::null_mut();
    // SAFETY: TOKEN_USER begins with the pointer to the identifier, which
    // lies in the same buffer.
    if unsafe { ConvertSidToStringSidW(*user.as_ptr().cast::<*mut c_void>(), &mut text) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(take_text(text))
}

/// Copies a terminated text that Windows allocated, and frees it.
fn take_text(text: *mut u16) -> String {
    // SAFETY: only called with a terminated text from LocalAlloc.
    unsafe {
        let length = (0..).take_while(|&i| *text.add(i) != 0).count();
        let copy = String::from_utf16_lossy(std::slice::from_raw_parts(text, length));
        LocalFree(text.cast());
        copy
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::os::windows::io::{AsRawHandle, BorrowedHandle};

    /// SE_KERNEL_OBJECT of SE_OBJECT_TYPE.
    const KERNEL_OBJECT: i32 = 6;
    /// Owner, access list and integrity label.
    const PARTS: u32 = 0x1 | 0x4 | 0x10;

    #[link(name = "advapi32")]
    unsafe extern "system" {
        fn GetSecurityInfo(
            handle: *mut c_void,
            kind: i32,
            parts: u32,
            owner: *mut *mut c_void,
            group: *mut *mut c_void,
            list: *mut *mut c_void,
            audit: *mut *mut c_void,
            descriptor: *mut *mut c_void,
        ) -> u32;
        fn ConvertSecurityDescriptorToStringSecurityDescriptorW(
            descriptor: *mut c_void,
            revision: u32,
            parts: u32,
            text: *mut *mut u16,
            length: *mut u32,
        ) -> i32;
    }

    fn text_of(descriptor: *mut c_void) -> String {
        let mut text = std::ptr::null_mut();
        // SAFETY: a valid descriptor and a place for the text.
        let ok = unsafe {
            ConvertSecurityDescriptorToStringSecurityDescriptorW(
                descriptor,
                SDDL_REVISION_1,
                PARTS,
                &mut text,
                std::ptr::null_mut(),
            )
        };
        assert_ne!(ok, 0, "{}", io::Error::last_os_error());
        // "AI" only says how the label was read, not what it is.
        take_text(text).replace("S:AI(", "S:(")
    }

    /// Who may open what is behind `handle`, as Windows has it.
    pub(crate) fn access_of(handle: BorrowedHandle) -> String {
        let none = std::ptr::null_mut;
        let mut descriptor: *mut c_void = std::ptr::null_mut();
        // SAFETY: a valid handle; only the descriptor is asked for.
        let error = unsafe {
            GetSecurityInfo(
                handle.as_raw_handle(),
                KERNEL_OBJECT,
                PARTS,
                none(),
                none(),
                none(),
                none(),
                &mut descriptor,
            )
        };
        assert_eq!(error, 0);
        let text = text_of(descriptor);
        // SAFETY: allocated by GetSecurityInfo, freed once.
        unsafe { LocalFree(descriptor) };
        text
    }

    /// What `access_of` says of a pipe that is only for this user. Written
    /// by Windows too, which has short names for some accounts. On a file or
    /// a pipe "everything" (GA) reads as FA.
    pub(crate) fn only_this_user() -> String {
        let text = description(&user_sid().unwrap()).replace(";GA;", ";FA;");
        text_of(
            OnlyThisUser::from_text(&text)
                .unwrap()
                .attributes
                .descriptor,
        )
    }

    #[test]
    fn the_user_is_a_real_account() {
        assert!(user_sid().unwrap().starts_with("S-1-5-"));
    }
}
