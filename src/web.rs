//! Asks a server for something small, over https only. Nothing about you or your PC is sent.
use windows::core::{w, PCWSTR};
use windows::Win32::Networking::WinHttp::*;

/// What it said, as a number like 200, and what it gave. Nothing if it didn't answer, or if it's more than `most` bytes.
pub fn get(host: &str, path: &str, most: usize) -> Option<(u32, Vec<u8>)> {
    struct H(*mut core::ffi::c_void);
    impl Drop for H { fn drop(&mut self) { if !self.0.is_null() { let _ = unsafe { WinHttpCloseHandle(self.0) }; } } }
    let wide = |t: &str| t.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (host, path) = (wide(host), wide(path));
    unsafe {
        let s = H(WinHttpOpen(w!("ChuckAndHolly"), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, None, None, 0));
        if s.0.is_null() { return None }
        let _ = WinHttpSetTimeouts(s.0, 8000, 8000, 8000, 8000);
        let c = H(WinHttpConnect(s.0, PCWSTR(host.as_ptr()), 443, 0));
        if c.0.is_null() { return None }
        let r = H(WinHttpOpenRequest(c.0, w!("GET"), PCWSTR(path.as_ptr()), None, None, std::ptr::null(), WINHTTP_FLAG_SECURE));
        if r.0.is_null() { return None }
        WinHttpSendRequest(r.0, None, None, 0, 0, 0).ok()?;
        WinHttpReceiveResponse(r.0, std::ptr::null_mut()).ok()?;
        let (mut code, mut four) = (0u32, 4u32);
        WinHttpQueryHeaders(r.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, None, Some(&mut code as *mut u32 as _), &mut four, std::ptr::null_mut()).ok()?;
        let mut all = vec![];
        loop {
            let (mut b, mut n) = ([0u8; 8192], 0u32);
            WinHttpReadData(r.0, b.as_mut_ptr() as _, 8192, &mut n).ok()?;
            if n == 0 { return Some((code, all)) }
            all.extend(&b[..n as usize]);
            if all.len() > most { return None }
        }
    }
}
