use std::sync::OnceLock;

use crate::archive_fmt::{self, ArchiveEntry};

static EMBEDDED_PAYLOAD: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/payload.bin"));
static UNPACKED: OnceLock<Result<Vec<ArchiveEntry>, String>> = OnceLock::new();

pub fn get_payload() -> Result<&'static [ArchiveEntry], String> {
    match UNPACKED.get_or_init(|| archive_fmt::unpack_entries(EMBEDDED_PAYLOAD)) {
        Ok(entries) => Ok(entries.as_slice()),
        Err(e) => Err(e.clone()),
    }
}

pub fn expected_dll_sha256() -> Option<[u8; 32]> {
    get_payload()
        .ok()
        .and_then(|items| items.iter().find(|e| e.path == "winmm.dll"))
        .map(|e| e.sha256)
}
