use crate::metadata::INITIALIZR_URL;
use crate::model::{GeneratedFile, ProjectConfig};
use std::fs;
use std::io::{Cursor, Read};
use std::path::Path;
use std::time::Duration;
use zip::ZipArchive;

/// Downloads starter.zip from start.spring.io and returns the raw zip bytes.
pub fn download_zip(cfg: &ProjectConfig) -> Result<Vec<u8>, String> {
    let mut url = format!(
        "{INITIALIZR_URL}/starter.zip?type={}&language={}&bootVersion={}&groupId={}&artifactId={}&name={}&description={}&packageName={}&packaging={}&javaVersion={}",
        url_encode(cfg.build_tool.initializr_type()),
        url_encode(cfg.language.initializr_id()),
        url_encode(&cfg.boot_version),
        url_encode(&cfg.group_id),
        url_encode(&cfg.artifact_id),
        url_encode(&cfg.name),
        url_encode(&cfg.description),
        url_encode(&cfg.package_name),
        url_encode(cfg.packaging.initializr_id()),
        url_encode(&cfg.java_version),
    );

    if !cfg.dependencies.is_empty() {
        url.push_str("&dependencies=");
        url.push_str(&url_encode(&cfg.dependencies.join(",")));
    }

    let resp = ureq::get(&url)
        .set("User-Agent", concat!("ruspring/", env!("CARGO_PKG_VERSION")))
        .timeout(Duration::from_secs(15))
        .call()
        .map_err(|e| format!("start.spring.io request failed: {e}"))?;

    let mut bytes = Vec::with_capacity(64 * 1024);
    resp.into_reader()
        .take(50 * 1024 * 1024)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("Failed to read response body: {e}"))?;

    Ok(bytes)
}

/// Extracts zip bytes directly into `target_dir` and returns the number of extracted files.
pub fn extract_zip_to_dir(zip_bytes: &[u8], target_dir: &Path) -> Result<usize, String> {
    fs::create_dir_all(target_dir)
        .map_err(|e| format!("Failed to create target directory {}: {e}", target_dir.display()))?;

    let cursor = Cursor::new(zip_bytes);
    let mut archive =
        ZipArchive::new(cursor).map_err(|e| format!("Invalid zip archive from Initializr: {e}"))?;

    let mut count = 0usize;
    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| format!("Failed reading zip entry {i}: {e}"))?;

        let Some(rel_path) = entry.enclosed_name().map(|p| p.to_path_buf()) else {
            continue;
        };

        let out_path = target_dir.join(&rel_path);
        if entry.is_dir() {
            fs::create_dir_all(&out_path)
                .map_err(|e| format!("Failed creating dir {}: {e}", out_path.display()))?;
        } else {
            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("Failed creating parent dir {}: {e}", parent.display()))?;
            }
            let mut out_file = fs::File::create(&out_path)
                .map_err(|e| format!("Failed creating file {}: {e}", out_path.display()))?;
            std::io::copy(&mut entry, &mut out_file)
                .map_err(|e| format!("Failed writing file {}: {e}", out_path.display()))?;

            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if let Some(mode) = entry.unix_mode() {
                    let _ = fs::set_permissions(&out_path, fs::Permissions::from_mode(mode));
                }
            }
            count += 1;
        }
    }

    Ok(count)
}

/// Converts generated in-memory files into a downloadable ZIP archive (used by Web UI).
pub fn files_to_zip(files: &[GeneratedFile]) -> Result<Vec<u8>, String> {
    let mut buf = Cursor::new(Vec::with_capacity(32 * 1024));
    {
        let mut writer = zip::ZipWriter::new(&mut buf);
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        for file in files {
            writer
                .start_file(&file.path, options)
                .map_err(|e| format!("Zip write error: {e}"))?;
            std::io::Write::write_all(&mut writer, file.content.as_bytes())
                .map_err(|e| format!("Zip write error: {e}"))?;
        }
        writer.finish().map_err(|e| format!("Zip finish error: {e}"))?;
    }
    Ok(buf.into_inner())
}

fn url_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}
