use crate::models::{ArchiveEntryInfo, ArchiveFormat, CompressionLevel};
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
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

pub fn extract_archive(
    archive_path: &Path,
    dest_dir: &Path,
    password: &str,
    mut on_progress: impl FnMut(usize, usize, &str),
) -> io::Result<()> {
    fs::create_dir_all(dest_dir)?;
    let name_lower = archive_path
        .file_name()
        .map(|s| s.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();

    if name_lower.ends_with(".zip") {
        let file = File::open(archive_path)?;
        let mut archive = ZipArchive::new(file).map_err(to_io_err)?;
        let total = archive.len().max(1);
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
            on_progress(i + 1, total, &enclosed.to_string_lossy());
            if entry.is_dir() {
                fs::create_dir_all(&target)?;
            } else {
                if let Some(parent) = target.parent() {
                    fs::create_dir_all(parent)?;
                }
                let mut out_file = File::create(&target)?;
                io::copy(&mut entry, &mut out_file)?;
            }
        }
        return Ok(());
    }

    if name_lower.ends_with(".7z") {
        on_progress(0, 1, &archive_path.to_string_lossy());
        if password.is_empty() {
            sevenz_rust::decompress_file(archive_path, dest_dir)
                .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;
        } else {
            sevenz_rust::decompress_file_with_password(
                archive_path,
                dest_dir,
                password.into(),
            )
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;
        }
        on_progress(1, 1, "Complete");
        return Ok(());
    }

    if name_lower.ends_with(".tar") || name_lower.ends_with(".tar.gz") || name_lower.ends_with(".tgz") {
        let file = File::open(archive_path)?;
        let reader: Box<dyn Read> = if name_lower.ends_with(".tar") {
            Box::new(file)
        } else {
            Box::new(GzDecoder::new(file))
        };
        let mut tar = tar::Archive::new(reader);
        tar.unpack(dest_dir)?;
        on_progress(1, 1, "Complete");
        return Ok(());
    }

    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "Unsupported archive format",
    ))
}

pub fn create_archive(
    sources: &[PathBuf],
    output_path: &Path,
    format: ArchiveFormat,
    level: CompressionLevel,
    password: &str,
    mut on_progress: impl FnMut(usize, usize, &str),
) -> io::Result<()> {
    let mut files_to_add: Vec<(PathBuf, String)> = Vec::new();
    for src in sources {
        let base_parent = src.parent().unwrap_or_else(|| Path::new(""));
        collect_recursive(src, base_parent, &mut files_to_add)?;
    }
    let total = files_to_add.len().max(1);

    match format {
        ArchiveFormat::Zip => {
            let file = File::create(output_path)?;
            let mut writer = ZipWriter::new(file);
            let mut opts = SimpleFileOptions::default().compression_method(match level {
                CompressionLevel::Store => CompressionMethod::Stored,
                _ => CompressionMethod::Deflated,
            });
            if !password.is_empty() {
                opts = opts.with_aes_encryption(zip::AesMode::Aes256, password);
            }
            for (idx, (disk_path, rel_name)) in files_to_add.iter().enumerate() {
                on_progress(idx + 1, total, rel_name);
                if disk_path.is_dir() {
                    writer.add_directory(rel_name, opts).map_err(to_io_err)?;
                } else {
                    writer.start_file(rel_name, opts).map_err(to_io_err)?;
                    let mut f = File::open(disk_path)?;
                    io::copy(&mut f, &mut writer)?;
                }
            }
            writer.finish().map_err(to_io_err)?;
            Ok(())
        }
        ArchiveFormat::SevenZip => {
            let file = File::create(output_path)?;
            let mut writer = sevenz_rust::SevenZWriter::new(file)
                .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;
            for (idx, (disk_path, rel_name)) in files_to_add.iter().enumerate() {
                on_progress(idx + 1, total, rel_name);
                if disk_path.is_file() {
                    let entry = sevenz_rust::SevenZArchiveEntry::from_path(
                        disk_path,
                        rel_name.clone(),
                    );
                    let f = File::open(disk_path)?;
                    writer
                        .push_archive_entry(entry, Some(f))
                        .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;
                }
            }
            writer
                .finish()
                .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;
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
                Box::new(file)
            } else {
                Box::new(GzEncoder::new(file, gz_level))
            };
            let mut tar = tar::Builder::new(writer);
            for (idx, (disk_path, rel_name)) in files_to_add.iter().enumerate() {
                on_progress(idx + 1, total, rel_name);
                if disk_path.is_dir() {
                    tar.append_dir(rel_name, disk_path)?;
                } else {
                    tar.append_path_with_name(disk_path, rel_name)?;
                }
            }
            tar.finish()?;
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
