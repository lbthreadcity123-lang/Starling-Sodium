/// Kênh báo server có cho phép client tự tải mod hay không (configuration phase).
pub const CHANNEL: &str = "sunrise:mod_download_cap";

/// 1 byte cờ: 0 = không cho tải, 1 = cho phép tải.
pub const DISABLED: &[u8] = &[0];
pub const ENABLED: &[u8] = &[1];

pub fn encode(allowed: bool) -> &'static [u8] {
    if allowed { ENABLED } else { DISABLED }
}

pub fn decode(data: &[u8]) -> Option<bool> {
    match data {
        [0] => Some(false),
        [1] => Some(true),
        _ => None,
    }
}
