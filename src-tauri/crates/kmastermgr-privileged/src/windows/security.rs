use crate::runtime::RequesterIdentity;
use std::{
    io,
    mem::size_of,
    os::windows::ffi::OsStrExt,
    path::{Path, PathBuf},
    ptr,
};
use windows_sys::Win32::{
    Foundation::{CloseHandle, LocalFree, HANDLE},
    Security::{
        Authorization::{
            ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW,
        },
        GetTokenInformation, SetKernelObjectSecurity, TokenSessionId, TokenUser,
        DACL_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES, TOKEN_QUERY,
        TOKEN_USER,
    },
    Storage::FileSystem::{
        GetFileAttributesW, FILE_ATTRIBUTE_REPARSE_POINT, INVALID_FILE_ATTRIBUTES,
    },
    System::{
        Com::CoTaskMemFree,
        Pipes::GetNamedPipeClientProcessId,
        Threading::{
            GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION,
        },
    },
    UI::Shell::{FOLDERID_LocalAppData, FOLDERID_ProgramFiles, SHGetKnownFolderPath},
};

struct Handle(HANDLE);
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}

/// Derive the interactive requester identity from the authenticated pipe
/// client process token; request payloads never supply their own identity.
pub(crate) fn pipe_client_identity(pipe: HANDLE) -> io::Result<RequesterIdentity> {
    let mut pid = 0u32;
    if unsafe { GetNamedPipeClientProcessId(pipe, &mut pid) } == 0 || pid == 0 {
        return Err(io::Error::last_os_error());
    }
    process_identity(pid)
}

fn process_identity(pid: u32) -> io::Result<RequesterIdentity> {
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if process.is_null() {
        return Err(io::Error::last_os_error());
    }
    let process = Handle(process);
    let mut token = ptr::null_mut();
    if unsafe { OpenProcessToken(process.0, TOKEN_QUERY, &mut token) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let token = Handle(token);
    let mut required = 0u32;
    unsafe {
        GetTokenInformation(token.0, TokenUser, ptr::null_mut(), 0, &mut required);
    }
    if !(size_of::<TOKEN_USER>() as u32..=65536).contains(&required) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "pipe client token user information is unavailable",
        ));
    }
    let mut user = vec![0usize; (required as usize).div_ceil(size_of::<usize>())];
    if unsafe {
        GetTokenInformation(
            token.0,
            TokenUser,
            user.as_mut_ptr().cast(),
            required,
            &mut required,
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    let sid = unsafe { (*(user.as_ptr().cast::<TOKEN_USER>())).User.Sid };
    let mut raw_sid = ptr::null_mut();
    if sid.is_null()
        || unsafe { ConvertSidToStringSidW(sid, &mut raw_sid) } == 0
        || raw_sid.is_null()
    {
        return Err(io::Error::last_os_error());
    }
    let mut sid_len = 0usize;
    unsafe {
        while *raw_sid.add(sid_len) != 0 {
            sid_len += 1;
        }
    }
    let user_sid =
        String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(raw_sid, sid_len) });
    unsafe { LocalFree(raw_sid.cast()) };
    let mut session_id = 0u32;
    if unsafe {
        GetTokenInformation(
            token.0,
            TokenSessionId,
            (&mut session_id as *mut u32).cast(),
            size_of::<u32>() as u32,
            &mut required,
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    if user_sid.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "pipe client has an empty user SID",
        ));
    }
    Ok(RequesterIdentity {
        user_sid,
        session_id,
    })
}

pub(crate) fn wide(value: impl AsRef<std::ffi::OsStr>) -> Vec<u16> {
    value.as_ref().encode_wide().chain(Some(0)).collect()
}
pub(crate) fn allow_process_identity_query() -> io::Result<()> {
    // Client authentication needs only the image path. Grant interactive users
    // QUERY_LIMITED_INFORMATION, never memory access, termination, or duplication.
    let descriptor = Descriptor::new("D:P(A;;GA;;;SY)(A;;GA;;;BA)(A;;0x1000;;;IU)")?;
    if unsafe {
        SetKernelObjectSecurity(
            GetCurrentProcess(),
            DACL_SECURITY_INFORMATION,
            descriptor.raw(),
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}
pub(crate) fn program_files() -> io::Result<PathBuf> {
    known_folder(&FOLDERID_ProgramFiles, "Program Files")
}
pub(crate) fn local_app_data() -> io::Result<PathBuf> {
    known_folder(&FOLDERID_LocalAppData, "LocalAppData")
}
fn known_folder(id: &windows_sys::core::GUID, name: &str) -> io::Result<PathBuf> {
    let mut raw = ptr::null_mut();
    let hr = unsafe { SHGetKnownFolderPath(id, 0, ptr::null_mut(), &mut raw) };
    if hr < 0 {
        return Err(io::Error::other(format!(
            "{name} lookup failed HRESULT=0x{hr:08x}"
        )));
    }
    let mut length = 0;
    unsafe {
        while *raw.add(length) != 0 {
            length += 1;
        }
    }
    let result = PathBuf::from(String::from_utf16_lossy(unsafe {
        std::slice::from_raw_parts(raw, length)
    }));
    unsafe { CoTaskMemFree(raw.cast()) };
    reject_reparse(&result)?;
    Ok(result)
}
pub(crate) fn reject_reparse(path: &Path) -> io::Result<()> {
    let attributes = unsafe { GetFileAttributesW(wide(path).as_ptr()) };
    if attributes == INVALID_FILE_ATTRIBUTES {
        return Err(io::Error::last_os_error());
    }
    if attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "privileged path is a reparse point",
        ));
    }
    Ok(())
}
pub(crate) struct Descriptor(PSECURITY_DESCRIPTOR);
impl Descriptor {
    pub(crate) fn new(sddl: &str) -> io::Result<Self> {
        let mut raw = ptr::null_mut();
        if unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                wide(sddl).as_ptr(),
                1,
                &mut raw,
                ptr::null_mut(),
            )
        } == 0
        {
            return Err(io::Error::last_os_error());
        }
        Ok(Self(raw))
    }
    pub(crate) fn attributes(&self) -> SECURITY_ATTRIBUTES {
        SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: self.0,
            bInheritHandle: 0,
        }
    }
    pub(crate) fn raw(&self) -> PSECURITY_DESCRIPTOR {
        self.0
    }
}
impl Drop for Descriptor {
    fn drop(&mut self) {
        unsafe { LocalFree(self.0) };
    }
}
