//! Offline build: WinHTTP networking is permanently disabled at compile time.
use windows::core::*;
use windows::Win32::Foundation::E_ACCESSDENIED;

const LIMIT: usize = 8 << 20;

pub fn get(url: &str) -> Result<String> {
    get_up_to(url, LIMIT)
}
/// The same for what may be longer.
pub fn get_up_to(url: &str, limit: usize) -> Result<String> {
    fetch(url, limit, |_| {}).map(|b| String::from_utf8_lossy(&b).into_owned())
}
/// The server has answered that there is no such thing.
pub fn missing(e: &Error) -> bool {
    e.code() == status(404)
}
fn status(code: u32) -> HRESULT {
    HRESULT(0x8019_0000u32 as i32 | code as i32)
}

/// Permanently disabled: no HTTP/HTTPS connections can be opened by this build.
pub fn fetch(_url: &str, _limit: usize, _so_far: impl FnMut(usize)) -> Result<Vec<u8>> {
    Err(Error::new(E_ACCESSDENIED, "Network access disabled in offline build"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_network_requests_are_blocked() {
        for url in ["https://api.github.com/repos/fursonek/smooth/releases/latest", "https://api.open-meteo.com/v1/forecast", "http://example.com/a", ""] {
            let err = fetch(url, 1024, |_| {}).unwrap_err();
            assert_eq!(err.code(), E_ACCESSDENIED);
            assert!(!missing(&err));
        }
        assert!(get("https://example.com").is_err());
        assert!(get_up_to("https://example.com", 1024).is_err());
    }
}
