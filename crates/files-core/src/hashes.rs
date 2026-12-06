use crate::models::FileHashes;
use md5::{Digest as _, Md5};
use sha1::Sha1;
use sha2::{Sha256, Sha512};
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

pub fn compute_file_hashes(
    path: &Path,
    cancel: &AtomicBool,
    mut on_progress: impl FnMut(u64, u64),
) -> std::io::Result<FileHashes> {
    let file = File::open(path)?;
    let total = file.metadata()?.len();
    let mut reader = BufReader::with_capacity(256 * 1024, file);

    let mut md5_hasher = Md5::new();
    let mut sha1_hasher = Sha1::new();
    let mut sha256_hasher = Sha256::new();
    let mut sha512_hasher = Sha512::new();
    let mut crc32_hasher = crc32fast::Hasher::new();

    let mut buf = vec![0u8; 256 * 1024];
    let mut done = 0u64;

    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err(std::io::Error::new(
                std::io::ErrorKind::Interrupted,
                "Hash calculation cancelled",
            ));
        }
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        let chunk = &buf[..n];
        md5_hasher.update(chunk);
        sha1_hasher.update(chunk);
        sha256_hasher.update(chunk);
        sha512_hasher.update(chunk);
        crc32_hasher.update(chunk);
        done += n as u64;
        on_progress(done, total);
    }

    Ok(FileHashes {
        md5: to_hex(&md5_hasher.finalize()),
        sha1: to_hex(&sha1_hasher.finalize()),
        sha256: to_hex(&sha256_hasher.finalize()),
        sha512: to_hex(&sha512_hasher.finalize()),
        crc32: format!("{:08x}", crc32_hasher.finalize()),
    })
}

fn to_hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write;
        let _ = write!(&mut s, "{b:02x}");
    }
    s
}
