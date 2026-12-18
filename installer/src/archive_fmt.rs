//! Compact embedded archive format + SHA-256 + Windows Cabinet LZMS compression.
//! Shared between `build.rs` (packer) and runtime `payload.rs` (unpacker).
#![allow(dead_code)]

use std::ffi::c_void;
use std::ptr;

pub const MAGIC: &[u8; 5] = b"G6RO1";
pub const FLAG_RAW: u8 = 0;
pub const FLAG_LZMS: u8 = 1;
const COMPRESS_ALGORITHM_LZMS: u32 = 5;

#[derive(Debug, Clone)]
pub struct ArchiveEntry {
    pub path: String,
    pub sha256: [u8; 32],
    pub data: Vec<u8>,
}

#[cfg(windows)]
#[link(name = "cabinet")]
unsafe extern "system" {
    fn CreateCompressor(
        Algorithm: u32,
        AllocationRoutines: *const c_void,
        CompressorHandle: *mut *mut c_void,
    ) -> i32;
    fn Compress(
        CompressorHandle: *mut c_void,
        UncompressedData: *const c_void,
        UncompressedDataSize: usize,
        CompressedBuffer: *mut c_void,
        CompressedBufferSize: usize,
        CompressedDataSize: *mut usize,
    ) -> i32;
    fn CloseCompressor(CompressorHandle: *mut c_void) -> i32;

    fn CreateDecompressor(
        Algorithm: u32,
        AllocationRoutines: *const c_void,
        DecompressorHandle: *mut *mut c_void,
    ) -> i32;
    fn Decompress(
        DecompressorHandle: *mut c_void,
        CompressedData: *const c_void,
        CompressedDataSize: usize,
        UncompressedBuffer: *mut c_void,
        UncompressedBufferSize: usize,
        UncompressedDataSize: *mut usize,
    ) -> i32;
    fn CloseDecompressor(DecompressorHandle: *mut c_void) -> i32;
}

/// Pure-Rust SHA-256 digest (FIPS 180-4) with zero external dependencies.
pub fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
        0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
        0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
        0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
        0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];

    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut padded = Vec::with_capacity(data.len() + 72);
    padded.extend_from_slice(data);
    padded.push(0x80);
    while (padded.len() % 64) != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in padded.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }

        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut out = [0u8; 32];
    for (i, val) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&val.to_be_bytes());
    }
    out
}

pub fn sha256_hex(digest: &[u8; 32]) -> String {
    let mut s = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(s, "{b:02x}");
    }
    s
}

#[cfg(windows)]
fn compress_lzms(raw: &[u8]) -> Option<Vec<u8>> {
    unsafe {
        let mut handle: *mut c_void = ptr::null_mut();
        if CreateCompressor(COMPRESS_ALGORITHM_LZMS, ptr::null(), &mut handle) == 0 || handle.is_null() {
            return None;
        }
        let mut needed: usize = 0;
        let _ = Compress(
            handle,
            raw.as_ptr() as *const c_void,
            raw.len(),
            ptr::null_mut(),
            0,
            &mut needed,
        );
        if needed == 0 {
            CloseCompressor(handle);
            return None;
        }
        let mut buf = vec![0u8; needed];
        let mut actual: usize = 0;
        let ok = Compress(
            handle,
            raw.as_ptr() as *const c_void,
            raw.len(),
            buf.as_mut_ptr() as *mut c_void,
            buf.len(),
            &mut actual,
        );
        CloseCompressor(handle);
        if ok == 0 {
            return None;
        }
        buf.truncate(actual);
        Some(buf)
    }
}

#[cfg(not(windows))]
fn compress_lzms(_raw: &[u8]) -> Option<Vec<u8>> {
    None
}

#[cfg(windows)]
fn decompress_lzms(compressed: &[u8], expected_len: usize) -> Result<Vec<u8>, String> {
    unsafe {
        let mut handle: *mut c_void = ptr::null_mut();
        if CreateDecompressor(COMPRESS_ALGORITHM_LZMS, ptr::null(), &mut handle) == 0 || handle.is_null() {
            return Err("CreateDecompressor failed (cabinet.dll)".to_string());
        }
        let mut out = vec![0u8; expected_len];
        let mut actual: usize = 0;
        let ok = Decompress(
            handle,
            compressed.as_ptr() as *const c_void,
            compressed.len(),
            out.as_mut_ptr() as *mut c_void,
            out.len(),
            &mut actual,
        );
        CloseDecompressor(handle);
        if ok == 0 || actual != expected_len {
            return Err(format!("Decompress failed (ok={ok}, actual={actual}, expected={expected_len})"));
        }
        Ok(out)
    }
}

#[cfg(not(windows))]
fn decompress_lzms(_compressed: &[u8], _expected_len: usize) -> Result<Vec<u8>, String> {
    Err("LZMS decompression requires Windows".to_string())
}

pub fn pack_entries(items: &[(&str, &[u8])]) -> Vec<u8> {
    let mut raw = Vec::new();
    raw.extend_from_slice(&(items.len() as u32).to_le_bytes());
    for (path, data) in items {
        let path_bytes = path.as_bytes();
        let digest = sha256(data);
        raw.extend_from_slice(&(path_bytes.len() as u16).to_le_bytes());
        raw.extend_from_slice(path_bytes);
        raw.extend_from_slice(&(data.len() as u64).to_le_bytes());
        raw.extend_from_slice(&digest);
        raw.extend_from_slice(data);
    }

    let (flags, body) = match compress_lzms(&raw) {
        Some(comp) if comp.len() < raw.len() => (FLAG_LZMS, comp),
        _ => (FLAG_RAW, raw.clone()),
    };

    let mut blob = Vec::with_capacity(14 + body.len());
    blob.extend_from_slice(MAGIC);
    blob.push(flags);
    blob.extend_from_slice(&(raw.len() as u64).to_le_bytes());
    blob.extend_from_slice(&body);
    blob
}

pub fn unpack_entries(blob: &[u8]) -> Result<Vec<ArchiveEntry>, String> {
    if blob.len() < 14 || &blob[0..5] != MAGIC {
        return Err("Arhiva interna invalida (magic mismatch).".to_string());
    }
    let flags = blob[5];
    let raw_len = u64::from_le_bytes(blob[6..14].try_into().unwrap()) as usize;
    let body = &blob[14..];

    let raw = match flags {
        FLAG_RAW => body.to_vec(),
        FLAG_LZMS => decompress_lzms(body, raw_len)?,
        other => return Err(format!("Tip compresie necunoscut: {other}")),
    };

    if raw.len() < 4 {
        return Err("Date arhiva trunchiate.".to_string());
    }
    let count = u32::from_le_bytes(raw[0..4].try_into().unwrap()) as usize;
    let mut pos = 4usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        if pos + 2 > raw.len() {
            return Err("Header intrare corupt.".to_string());
        }
        let plen = u16::from_le_bytes(raw[pos..pos + 2].try_into().unwrap()) as usize;
        pos += 2;
        if pos + plen + 8 + 32 > raw.len() {
            return Err("Date intrare trunchiate.".to_string());
        }
        let path = String::from_utf8(raw[pos..pos + plen].to_vec())
            .map_err(|_| "Nume fisier invalid UTF-8.".to_string())?;
        pos += plen;
        let dlen = u64::from_le_bytes(raw[pos..pos + 8].try_into().unwrap()) as usize;
        pos += 8;
        let mut expected_sha = [0u8; 32];
        expected_sha.copy_from_slice(&raw[pos..pos + 32]);
        pos += 32;
        if pos + dlen > raw.len() {
            return Err(format!("Continut trunchiat pentru {path}."));
        }
        let data = raw[pos..pos + dlen].to_vec();
        pos += dlen;
        if sha256(&data) != expected_sha {
            return Err(format!("Verificare SHA-256 esuata pentru {path}."));
        }
        out.push(ArchiveEntry {
            path,
            sha256: expected_sha,
            data,
        });
    }
    Ok(out)
}
