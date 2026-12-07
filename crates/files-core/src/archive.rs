use crate::models::{ArchiveEntryInfo, ArchiveFormat, CompressionLevel};
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{self, BufReader, BufWriter, Read, Seek, SeekFrom, Write};
#[cfg(windows)]
use std::os::windows::process::CommandExt;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

pub fn list_archive_entries(archive_path: &Path) -> io::Result<Vec<ArchiveEntryInfo>> {
    let name_lower = archive_path
        .file_name()
        .map(|s| s.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();

    if name_lower.ends_with(".zip") {
        let file = File::open(archive_path)?;
        let mut archive = ZipArchive::new(file).map_err(to_io_err)?;
        let mut out = Vec::with_capacity(archive.len());
        for i in 0..archive.len() {
            let entry = archive.by_index_raw(i).map_err(to_io_err)?;
            let inner = entry.name().replace('\\', "/");
            let clean = inner.trim_end_matches('/');
            let name = clean.rsplit('/').next().unwrap_or(clean).to_string();
            let modified = entry.last_modified().map(|dt| {
                format!(
                    "{:04}-{:02}-{:02} {:02}:{:02}",
                    dt.year(),
                    dt.month(),
                    dt.day(),
                    dt.hour(),
                    dt.minute()
                )
            });
            out.push(ArchiveEntryInfo {
                inner_path: inner,
                name,
                is_dir: entry.is_dir(),
                size: entry.size(),
                compressed_size: entry.compressed_size(),
                modified,
            });
        }
        return Ok(out);
    }

    if name_lower.ends_with(".7z") {
        let file = File::open(archive_path)?;
        let len = file.metadata()?.len();
        let archive = sevenz_rust::Archive::read(&mut io::BufReader::new(file), len, &[])
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?;
        let mut out = Vec::with_capacity(archive.files.len());
        for entry in &archive.files {
            let inner = entry.name.replace('\\', "/");
            let clean = inner.trim_end_matches('/');
            let name = clean.rsplit('/').next().unwrap_or(clean).to_string();
            out.push(ArchiveEntryInfo {
                inner_path: inner,
                name,
                is_dir: entry.is_directory,
                size: entry.size,
                compressed_size: entry.compressed_size,
                modified: None,
            });
        }
        return Ok(out);
    }

    if name_lower.ends_with(".tar") || name_lower.ends_with(".tar.gz") || name_lower.ends_with(".tgz") {
        let file = File::open(archive_path)?;
        let reader: Box<dyn Read> = if name_lower.ends_with(".tar") {
            Box::new(file)
        } else {
            Box::new(GzDecoder::new(file))
        };
        let mut tar = tar::Archive::new(reader);
        let mut out = Vec::new();
        for entry_res in tar.entries()? {
            let entry = entry_res?;
            let path = entry.path()?.to_string_lossy().replace('\\', "/");
            let clean = path.trim_end_matches('/');
            let name = clean.rsplit('/').next().unwrap_or(clean).to_string();
            let is_dir = entry.header().entry_type().is_dir();
            let size = entry.header().size().unwrap_or(0);
            out.push(ArchiveEntryInfo {
                inner_path: path,
                name,
                is_dir,
                size,
                compressed_size: size,
                modified: None,
            });
        }
        return Ok(out);
    }

    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "Unsupported archive format for listing",
    ))
}

/// Checks if archive has a single top-level root folder/item (used for Smart Extract).
pub fn is_single_root_archive(archive_path: &Path) -> bool {
    let Ok(entries) = list_archive_entries(archive_path) else {
        return false;
    };
    let mut roots = HashSet::new();
    for e in entries {
        let clean = e.inner_path.trim_matches('/');
        if clean.is_empty() {
            continue;
        }
        let first = clean.split('/').next().unwrap_or(clean);
        roots.insert(first.to_ascii_lowercase());
        if roots.len() > 1 {
            return false;
        }
    }
    roots.len() == 1
}

fn sanitize_archive_rel_path(raw: &str) -> Option<PathBuf> {
    let normalized = raw.replace('\\', "/");
    let mut clean = PathBuf::new();
    for comp in Path::new(&normalized).components() {
        if let Component::Normal(seg) = comp {
            clean.push(seg);
        }
    }
    if clean.as_os_str().is_empty() {
        None
    } else {
        Some(clean)
    }
}

fn clear_readonly_if_exists(path: &Path) {
    if let Ok(meta) = fs::metadata(path) {
        let mut perms = meta.permissions();
        if perms.readonly() {
            perms.set_readonly(false);
            let _ = fs::set_permissions(path, perms);
        }
    }
}

fn copy_with_progress(
    reader: &mut dyn Read,
    writer: &mut dyn Write,
    done_bytes: &mut u64,
    total_bytes: u64,
    item_name: &str,
    last_emit: &mut Instant,
    on_progress: &mut dyn FnMut(u64, u64, &str),
) -> io::Result<()> {
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        writer.write_all(&buf[..n])?;
        *done_bytes += n as u64;
        if last_emit.elapsed().as_millis() >= 45 {
            *last_emit = Instant::now();
            on_progress((*done_bytes).min(total_bytes), total_bytes, item_name);
        }
    }
    Ok(())
}

fn extract_sevenz_native(
    archive_path: &Path,
    dest_dir: &Path,
    password: &str,
    on_progress: &mut dyn FnMut(u64, u64, &str),
) -> io::Result<()> {
    let mut file = File::open(archive_path)?;
    let len = file.metadata()?.len();
    file.seek(SeekFrom::Start(0))?;
    let pw = if password.is_empty() {
        sevenz_rust::Password::empty()
    } else {
        sevenz_rust::Password::from(password)
    };
    let mut reader = sevenz_rust::SevenZReader::new(file, len, pw).map_err(to_io_err)?;
    let total_bytes: u64 = reader
        .archive()
        .files
        .iter()
        .map(|f| f.size.max(1))
        .sum::<u64>()
        .max(1);
    let mut done_bytes = 0u64;
    let mut last_emit = Instant::now();
    on_progress(0, total_bytes, &archive_path.to_string_lossy());

    reader
        .for_each_entries(|entry, r| {
            let Some(rel) = sanitize_archive_rel_path(entry.name()) else {
                // Skip unsafe or empty paths cleanly while advancing compressed stream if needed.
                let _ = io::copy(r, &mut io::sink());
                return Ok(true);
            };
            let target = dest_dir.join(&rel);
            let item_label = rel.to_string_lossy().to_string();
            if entry.is_directory() {
                fs::create_dir_all(&target).map_err(sevenz_rust::Error::io)?;
                done_bytes += 1;
                if last_emit.elapsed().as_millis() >= 45 {
                    last_emit = Instant::now();
                    on_progress(done_bytes.min(total_bytes), total_bytes, &item_label);
                }
                return Ok(true);
            }
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent).map_err(sevenz_rust::Error::io)?;
            }
            clear_readonly_if_exists(&target);
            let out_f = File::create(&target).map_err(sevenz_rust::Error::io)?;
            let mut writer = BufWriter::with_capacity(64 * 1024, out_f);
            let mut copy_err: Option<io::Error> = None;
            let mut buf = [0u8; 64 * 1024];
            loop {
                match r.read(&mut buf) {
                    Ok(0) => break,
                    Ok(n) => {
                        if let Err(e) = writer.write_all(&buf[..n]) {
                            copy_err = Some(e);
                            break;
                        }
                        done_bytes += n as u64;
                        if last_emit.elapsed().as_millis() >= 45 {
                            last_emit = Instant::now();
                            on_progress(done_bytes.min(total_bytes), total_bytes, &item_label);
                        }
                    }
                    Err(e) => {
                        copy_err = Some(e);
                        break;
                    }
                }
            }
            if let Some(e) = copy_err {
                return Err(sevenz_rust::Error::io(e));
            }
            writer.flush().map_err(sevenz_rust::Error::io)?;
            if entry.size() == 0 {
                done_bytes += 1;
            }
            on_progress(done_bytes.min(total_bytes), total_bytes, &item_label);
            Ok(true)
        })
        .map_err(to_io_err)?;

    on_progress(total_bytes, total_bytes, "Complete");
    Ok(())
}

fn find_7z_binary() -> Option<PathBuf> {
    #[cfg(windows)]
    let candidates = [
        "C:\\Program Files\\7-Zip\\7z.exe",
        "C:\\Program Files (x86)\\7-Zip\\7z.exe",
    ];
    #[cfg(windows)]
    for c in candidates {
        let p = PathBuf::from(c);
        if p.is_file() {
            return Some(p);
        }
    }
    for name in ["7z", "7zz", "7za"] {
        let mut cmd = Command::new(name);
        cmd.arg("-h").stdout(Stdio::null()).stderr(Stdio::null());
        #[cfg(windows)]
        cmd.creation_flags(0x0800_0000);
        if cmd.status().is_ok() {
            return Some(PathBuf::from(name));
        }
    }
    None
}

fn extract_with_external_tools(
    archive_path: &Path,
    dest_dir: &Path,
    password: &str,
    on_progress: &mut dyn FnMut(u64, u64, &str),
) -> io::Result<()> {
    if let Some(bin) = find_7z_binary() {
        let mut cmd = Command::new(&bin);
        cmd.arg("x")
            .arg(archive_path)
            .arg(format!("-o{}", dest_dir.display()))
            .arg("-y")
            .arg("-bsp1");
        if !password.is_empty() {
            cmd.arg(format!("-p{password}"));
        }
        cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
        #[cfg(windows)]
        cmd.creation_flags(0x0800_0000);

        let mut child = cmd.spawn()?;
        let mut cur_item = archive_path
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        if let Some(mut stdout) = child.stdout.take() {
            let mut buf = [0u8; 512];
            let mut acc = String::new();
            while let Ok(n) = stdout.read(&mut buf) {
                if n == 0 {
                    break;
                }
                acc.push_str(&String::from_utf8_lossy(&buf[..n]));
                while let Some(pos) = acc.find(['\r', '\n']) {
                    let line = acc[..pos].trim().to_string();
                    acc.drain(..=pos);
                    if let Some(pct_idx) = line.find('%') {
                        let num_str = line[..pct_idx].trim().rsplit(' ').next().unwrap_or("");
                        if let Ok(pct) = num_str.parse::<u64>() {
                            if let Some(rest) = line[pct_idx + 1..].trim().strip_prefix("- ") {
                                if !rest.is_empty() {
                                    cur_item = rest.to_string();
                                }
                            }
                            on_progress(pct.min(100), 100, &cur_item);
                        }
                    }
                }
            }
        }
        let output = child.wait_with_output()?;
        if output.status.success() {
            on_progress(100, 100, "Complete");
            return Ok(());
        }
        let err_msg = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(io::Error::new(
            io::ErrorKind::Other,
            if err_msg.is_empty() {
                "7-Zip extraction failed".to_string()
            } else {
                err_msg
            },
        ));
    }

    #[cfg(windows)]
    if password.is_empty() {
        let win_tar = Path::new("C:\\Windows\\System32\\tar.exe");
        if win_tar.is_file() {
            on_progress(15, 100, &archive_path.to_string_lossy());
            let mut cmd = Command::new(win_tar);
            cmd.arg("-xf")
                .arg(archive_path)
                .arg("-C")
                .arg(dest_dir)
                .creation_flags(0x0800_0000);
            let out = cmd.output()?;
            if out.status.success() {
                on_progress(100, 100, "Complete");
                return Ok(());
            }
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            return Err(io::Error::new(
                io::ErrorKind::Other,
                if err.is_empty() { "tar.exe extraction failed".into() } else { err },
            ));
        }
    }

    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "Unsupported archive compression method or format (install 7-Zip for extended codecs)",
    ))
}

struct ProgressReader<R: Read, F: FnMut(u64)> {
    inner: R,
    read_bytes: u64,
    last_emit: Instant,
    on_bytes: F,
}

impl<R: Read, F: FnMut(u64)> Read for ProgressReader<R, F> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.inner.read(buf)?;
        if n > 0 {
            self.read_bytes += n as u64;
            if self.last_emit.elapsed().as_millis() >= 45 {
                self.last_emit = Instant::now();
                (self.on_bytes)(self.read_bytes);
            }
        }
        Ok(n)
    }
}

pub fn extract_archive(
    archive_path: &Path,
    dest_dir: &Path,
    password: &str,
    mut on_progress: impl FnMut(u64, u64, &str),
) -> io::Result<()> {
    fs::create_dir_all(dest_dir)?;
    let name_lower = archive_path
        .file_name()
        .map(|s| s.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();

    if name_lower.ends_with(".zip") {
        let file = File::open(archive_path)?;
        let mut archive = ZipArchive::new(BufReader::new(file)).map_err(to_io_err)?;
        let mut total_bytes = 0u64;
        for i in 0..archive.len() {
            if let Ok(raw) = archive.by_index_raw(i) {
                total_bytes += raw.size().max(1);
            }
        }
        let total_bytes = total_bytes.max(1);
        let mut done_bytes = 0u64;
        let mut last_emit = Instant::now();
        on_progress(0, total_bytes, &archive_path.to_string_lossy());

        for i in 0..archive.len() {
            let mut entry = if password.is_empty() {
                archive.by_index(i).map_err(to_io_err)?
            } else {
                archive
                    .by_index_decrypt(i, password.as_bytes())
                    .map_err(to_io_err)?
            };
            let Some(enclosed) = entry.enclosed_name().map(|p| p.to_path_buf()) else {
                continue;
            };
            let target = dest_dir.join(&enclosed);
            let label = enclosed.to_string_lossy().to_string();
            if entry.is_dir() {
                fs::create_dir_all(&target)?;
                done_bytes += 1;
                if last_emit.elapsed().as_millis() >= 45 {
                    last_emit = Instant::now();
                    on_progress(done_bytes.min(total_bytes), total_bytes, &label);
                }
            } else {
                if let Some(parent) = target.parent() {
                    fs::create_dir_all(parent)?;
                }
                clear_readonly_if_exists(&target);
                let out_f = File::create(&target)?;
                let mut out_writer = BufWriter::with_capacity(64 * 1024, out_f);
                copy_with_progress(
                    &mut entry,
                    &mut out_writer,
                    &mut done_bytes,
                    total_bytes,
                    &label,
                    &mut last_emit,
                    &mut on_progress,
                )?;
                out_writer.flush()?;
                if entry.size() == 0 {
                    done_bytes += 1;
                }
                on_progress(done_bytes.min(total_bytes), total_bytes, &label);
            }
        }
        on_progress(total_bytes, total_bytes, "Complete");
        return Ok(());
    }

    if name_lower.ends_with(".7z") {
        match extract_sevenz_native(archive_path, dest_dir, password, &mut on_progress) {
            Ok(()) => return Ok(()),
            Err(native_err) => {
                return extract_with_external_tools(archive_path, dest_dir, password, &mut on_progress)
                    .map_err(|fb_err| {
                        io::Error::new(
                            native_err.kind(),
                            format!("{native_err} ({fb_err})"),
                        )
                    });
            }
        }
    }

    if name_lower.ends_with(".tar") || name_lower.ends_with(".tar.gz") || name_lower.ends_with(".tgz") {
        let file = File::open(archive_path)?;
        let total_raw = file.metadata()?.len().max(1);
        on_progress(0, total_raw, &archive_path.to_string_lossy());
        {
            let counted = ProgressReader {
                inner: BufReader::new(file),
                read_bytes: 0,
                last_emit: Instant::now(),
                on_bytes: |b| on_progress(b.min(total_raw), total_raw, "Extracting..."),
            };
            let reader: Box<dyn Read> = if name_lower.ends_with(".tar") {
                Box::new(counted)
            } else {
                Box::new(GzDecoder::new(counted))
            };
            let mut tar = tar::Archive::new(reader);
            for entry_res in tar.entries()? {
                let mut entry = entry_res?;
                let rel_str = entry.path()?.to_string_lossy().to_string();
                let Some(rel) = sanitize_archive_rel_path(&rel_str) else {
                    continue;
                };
                let target = dest_dir.join(&rel);
                clear_readonly_if_exists(&target);
                entry.unpack_in(dest_dir)?;
            }
        }
        on_progress(total_raw, total_raw, "Complete");
        return Ok(());
    }

    extract_with_external_tools(archive_path, dest_dir, password, &mut on_progress)
}

pub fn create_archive(
    sources: &[PathBuf],
    output_path: &Path,
    format: ArchiveFormat,
    level: CompressionLevel,
    password: &str,
    mut on_progress: impl FnMut(u64, u64, &str),
) -> io::Result<()> {
    let mut files_to_add: Vec<(PathBuf, String)> = Vec::new();
    for src in sources {
        let base_parent = src.parent().unwrap_or_else(|| Path::new(""));
        collect_recursive(src, base_parent, &mut files_to_add)?;
    }
    let total_bytes: u64 = files_to_add
        .iter()
        .map(|(p, _)| {
            if p.is_dir() {
                1
            } else {
                fs::metadata(p).map(|m| m.len().max(1)).unwrap_or(1)
            }
        })
        .sum::<u64>()
        .max(1);
    let mut done_bytes = 0u64;
    let mut last_emit = Instant::now();
    on_progress(0, total_bytes, &output_path.to_string_lossy());

    match format {
        ArchiveFormat::Zip => {
            let file = File::create(output_path)?;
            let mut writer = ZipWriter::new(BufWriter::with_capacity(64 * 1024, file));
            let mut opts = SimpleFileOptions::default().compression_method(match level {
                CompressionLevel::Store => CompressionMethod::Stored,
                _ => CompressionMethod::Deflated,
            });
            if !password.is_empty() {
                opts = opts.with_aes_encryption(zip::AesMode::Aes256, password);
            }
            for (disk_path, rel_name) in &files_to_add {
                if disk_path.is_dir() {
                    writer.add_directory(rel_name, opts).map_err(to_io_err)?;
                    done_bytes += 1;
                    on_progress(done_bytes.min(total_bytes), total_bytes, rel_name);
                } else {
                    writer.start_file(rel_name, opts).map_err(to_io_err)?;
                    let mut f = BufReader::new(File::open(disk_path)?);
                    copy_with_progress(
                        &mut f,
                        &mut writer,
                        &mut done_bytes,
                        total_bytes,
                        rel_name,
                        &mut last_emit,
                        &mut on_progress,
                    )?;
                    on_progress(done_bytes.min(total_bytes), total_bytes, rel_name);
                }
            }
            writer.finish().map_err(to_io_err)?;
            on_progress(total_bytes, total_bytes, "Complete");
            Ok(())
        }
        ArchiveFormat::SevenZip => {
            let file = File::create(output_path)?;
            let mut writer = sevenz_rust::SevenZWriter::new(BufWriter::with_capacity(64 * 1024, file))
                .map_err(to_io_err)?;
            for (disk_path, rel_name) in &files_to_add {
                if disk_path.is_file() {
                    let entry = sevenz_rust::SevenZArchiveEntry::from_path(
                        disk_path,
                        rel_name.clone(),
                    );
                    let f = File::open(disk_path)?;
                    let base_done = done_bytes;
                    let file_len = f.metadata().map(|m| m.len().max(1)).unwrap_or(1);
                    let wrapped = ProgressReader {
                        inner: BufReader::new(f),
                        read_bytes: 0,
                        last_emit: Instant::now(),
                        on_bytes: |b| {
                            on_progress((base_done + b).min(total_bytes), total_bytes, rel_name);
                        },
                    };
                    writer
                        .push_archive_entry(entry, Some(wrapped))
                        .map_err(to_io_err)?;
                    done_bytes += file_len;
                    on_progress(done_bytes.min(total_bytes), total_bytes, rel_name);
                }
            }
            writer.finish().map_err(to_io_err)?;
            on_progress(total_bytes, total_bytes, "Complete");
            Ok(())
        }
        ArchiveFormat::Tar | ArchiveFormat::TarGz => {
            let file = File::create(output_path)?;
            let gz_level = match level {
                CompressionLevel::Store => Compression::none(),
                CompressionLevel::Fast => Compression::fast(),
                CompressionLevel::Normal => Compression::default(),
                CompressionLevel::Maximum | CompressionLevel::Ultra => Compression::best(),
            };
            let writer: Box<dyn Write> = if format == ArchiveFormat::Tar {
                Box::new(BufWriter::with_capacity(64 * 1024, file))
            } else {
                Box::new(GzEncoder::new(BufWriter::with_capacity(64 * 1024, file), gz_level))
            };
            let mut tar = tar::Builder::new(writer);
            for (disk_path, rel_name) in &files_to_add {
                if disk_path.is_dir() {
                    tar.append_dir(rel_name, disk_path)?;
                    done_bytes += 1;
                } else {
                    tar.append_path_with_name(disk_path, rel_name)?;
                    done_bytes += fs::metadata(disk_path).map(|m| m.len().max(1)).unwrap_or(1);
                }
                on_progress(done_bytes.min(total_bytes), total_bytes, rel_name);
            }
            tar.finish()?;
            on_progress(total_bytes, total_bytes, "Complete");
            Ok(())
        }
    }
}

fn collect_recursive(
    path: &Path,
    base_parent: &Path,
    out: &mut Vec<(PathBuf, String)>,
) -> io::Result<()> {
    let rel = path
        .strip_prefix(base_parent)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/");
    if path.is_dir() {
        out.push((path.to_path_buf(), format!("{rel}/")));
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            collect_recursive(&entry.path(), base_parent, out)?;
        }
    } else {
        out.push((path.to_path_buf(), rel));
    }
    Ok(())
}

fn to_io_err<E: std::fmt::Display>(e: E) -> io::Error {
    io::Error::new(io::ErrorKind::Other, e.to_string())
}
