//! Build both desktop targets. Only --publish may change Git or GitHub.
#[path = "../../../src/brand.rs"]
mod brand;
mod publish;

use anyhow::{bail, ensure, Context, Result};
use flate2::{write::GzEncoder, Compression};
use image::{codecs::png::PngEncoder, ImageEncoder};
use semver::Version;
use std::{
    env,
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
    process::Command,
};
use zip::{write::SimpleFileOptions, CompressionMethod, ZipWriter};

const WINDOWS: &str = if cfg!(all(windows, target_env = "msvc")) {
    "x86_64-pc-windows-msvc"
} else {
    "x86_64-pc-windows-gnu"
};
const LINUX: &str = "x86_64-unknown-linux-gnu";

fn main() -> Result<()> {
    env::set_current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))?;
    let version = read_version()?;
    let publish = match env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] => None,
        [flag] if flag == "--publish" => Some(publish::Release::prepare(&version)?),
        _ => bail!("Usage: cargo release [--publish]"),
    };
    println!("Building Redboard v{version} for Windows and Linux");
    let windows = build(WINDOWS, "redboard.exe")?;
    let linux = build(LINUX, "redboard")?;
    ensure!(
        read_version()? == version,
        "VERSION changed during the build. Please rebuild."
    );
    let output = package(Path::new("releases"), &version, &windows, &linux)?;
    println!("Release ready in {}", output.display());
    if let Some(release) = publish {
        release.publish(&output)?;
    }
    Ok(())
}

fn read_version() -> Result<Version> {
    let text = fs::read_to_string("VERSION").context("Cannot read VERSION")?;
    Version::parse(text.trim()).context("VERSION must contain a version such as 0.1.0")
}

// Rust embeds source locations in diagnostics, including paths into Cargo's
// registry. Keep the build machine's home and checkout out of public binaries.
fn release_flags() -> Result<String> {
    let mut flags = env::var("CARGO_ENCODED_RUSTFLAGS").unwrap_or_else(|_| {
        env::var("RUSTFLAGS")
            .unwrap_or_default()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join("\x1f")
    });
    for (path, alias) in [
        (env::home_dir(), "/home/builder"),
        (Some(env::current_dir()?), "/redboard"),
        (env::var_os("CARGO_HOME").map(PathBuf::from), "/cargo"),
        (env::var_os("RUSTUP_HOME").map(PathBuf::from), "/rustup"),
    ] {
        if let Some(path) = path.filter(|p| p.is_absolute()) {
            if !flags.is_empty() {
                flags.push('\x1f');
            }
            flags.push_str(&format!("--remap-path-prefix={}={alias}", path.display()));
        }
    }
    Ok(flags)
}

fn build(target: &str, name: &str) -> Result<PathBuf> {
    let mut cargo = Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    // Publishing credentials are only needed by GitHub CLI.
    cargo.env_remove("GH_TOKEN").env_remove("GITHUB_TOKEN");
    cargo.env("CARGO_ENCODED_RUSTFLAGS", release_flags()?);
    // MinGW also puts absolute import library paths in its COFF symbol table.
    cargo.env("CARGO_PROFILE_RELEASE_STRIP", "symbols");
    if cfg!(windows) && target == LINUX {
        // Zig supplies the Linux linker and glibc import libraries on Windows.
        cargo.args(["zigbuild", "--target", &format!("{target}.2.31")]);
    } else {
        cargo.args(["build", "--target", target]);
    }
    let status = cargo
        .args([
            "--locked",
            "--release",
            "--package",
            "redboard",
            "--bin",
            "redboard",
            "--target-dir",
            "target",
        ])
        .status()
        .context("Could not start Cargo")?;
    ensure!(
        status.success(),
        "Build failed for {target}. See the release prerequisites in README.md."
    );
    Ok(Path::new("target").join(target).join("release").join(name))
}

fn asset_names(version: &Version) -> [String; 2] {
    [
        format!("Redboard-{version}-windows-x86_64.zip"),
        format!("Redboard-{version}-linux-x86_64.tar.gz"),
    ]
}

fn archives(dir: &Path, version: &Version) -> Result<()> {
    let [windows, linux] = asset_names(version);
    let mut zip = ZipWriter::new(File::create(dir.join(windows))?);
    for name in ["redboard.exe", "VERSION"] {
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        zip.start_file(name, options)?;
        io::copy(&mut File::open(dir.join(name))?, &mut zip)?;
    }
    zip.finish()?.sync_all()?;

    let gzip = GzEncoder::new(File::create(dir.join(&linux))?, Compression::default());
    let mut tar = tar::Builder::new(gzip);
    let folder = Path::new(linux.trim_end_matches(".tar.gz"));
    for (name, mode) in [("redboard", 0o755), ("VERSION", 0o644)] {
        let mut file = File::open(dir.join(name))?;
        append(
            &mut tar,
            &folder.join(name),
            mode,
            file.metadata()?.len(),
            &mut file,
        )?;
    }
    let mut icon = Vec::new();
    PngEncoder::new(&mut icon).write_image(
        &brand::rgba(256),
        256,
        256,
        image::ExtendedColorType::Rgba8,
    )?;
    let installer = include_bytes!("../linux/install.sh");
    for (name, mode, data) in [
        ("redboard.png", 0o644, icon.as_slice()),
        ("install.sh", 0o755, installer.as_slice()),
    ] {
        append(&mut tar, &folder.join(name), mode, data.len() as u64, data)?;
    }
    tar.into_inner()?.finish()?.sync_all()?;
    Ok(())
}

// Set POSIX modes explicitly even when the build machine runs Windows.
fn append(
    tar: &mut tar::Builder<impl Write>,
    path: &Path,
    mode: u32,
    size: u64,
    data: impl io::Read,
) -> Result<()> {
    let mut header = tar::Header::new_gnu();
    header.set_mode(mode);
    header.set_size(size);
    header.set_cksum();
    tar.append_data(&mut header, path, data)?;
    Ok(())
}

fn package(releases: &Path, version: &Version, windows: &Path, linux: &Path) -> Result<PathBuf> {
    fs::create_dir_all(releases)?;
    ensure!(
        !releases.is_symlink(),
        "The releases folder must not be a link"
    );
    let destination = releases.join(version.to_string());
    let staging = tempfile::Builder::new()
        .prefix(".build-")
        .tempdir_in(releases)?;
    let next = staging.path().join("next");
    fs::create_dir(&next)?;
    fs::copy(windows, next.join("redboard.exe"))?;
    fs::copy(linux, next.join("redboard"))?;
    fs::write(next.join("VERSION"), format!("{version}\n"))?;
    archives(&next, version)?;

    // Keep the old release until both binaries and archives are ready.
    // All renames are on the same filesystem, even with a custom Cargo cache.
    let previous = staging.path().join("previous");
    let replacing = destination.try_exists()?;
    if replacing {
        ensure!(
            fs::symlink_metadata(&destination)?.is_dir(),
            "Expected a release directory at {}",
            destination.display()
        );
        fs::rename(&destination, &previous)
            .context("Close any running copies of this release and retry")?;
    }
    if let Err(error) = fs::rename(&next, &destination) {
        if replacing && fs::rename(&previous, &destination).is_err() {
            let backup = staging.keep().join("previous");
            bail!(
                "Release failed ({error}). The previous release is in {}",
                backup.display()
            );
        }
        return Err(error.into());
    }
    Ok(destination)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;
    use zip::ZipArchive;

    #[test]
    fn rebuild_replaces_only_current_version_and_refreshes_both_archives() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let releases = tmp.path().join("releases");
        let windows = tmp.path().join("windows");
        let linux = tmp.path().join("linux");
        fs::write(&windows, b"first")?;
        fs::write(&linux, b"linux")?;
        let older = package(&releases, &Version::new(0, 1, 0), &windows, &linux)?;
        let version = Version::parse("0.2.0-rc.1")?;
        let current = package(&releases, &version, &windows, &linux)?;
        fs::write(current.join("obsolete.exe"), b"stale")?;
        fs::write(&windows, b"second")?;
        fs::write(&linux, b"updated")?;
        assert_eq!(package(&releases, &version, &windows, &linux)?, current);
        assert_eq!(fs::read(older.join("redboard.exe"))?, b"first");
        assert!(!current.join("obsolete.exe").exists());
        assert_eq!(fs::read(current.join("redboard.exe"))?, b"second");
        assert_eq!(fs::read(current.join("redboard"))?, b"updated");
        assert_eq!(fs::read(current.join("VERSION"))?, b"0.2.0-rc.1\n");
        let [windows, linux] = asset_names(&version);
        let mut zip = ZipArchive::new(File::open(current.join(windows))?)?;
        assert_eq!(zip.len(), 2);
        for name in ["redboard.exe", "VERSION"] {
            let mut entry = zip.by_name(name)?;
            let mut bytes = Vec::new();
            entry.read_to_end(&mut bytes)?;
            assert_eq!(bytes, fs::read(current.join(name))?);
        }
        let mut tar = tar::Archive::new(flate2::read::GzDecoder::new(File::open(
            current.join(&linux),
        )?));
        let mut entries = tar.entries()?;
        for (name, mode) in [
            ("redboard", 0o755),
            ("VERSION", 0o644),
            ("redboard.png", 0o644),
            ("install.sh", 0o755),
        ] {
            let mut entry = entries.next().unwrap()?;
            assert_eq!(
                entry.path()?.as_ref(),
                Path::new(linux.trim_end_matches(".tar.gz")).join(name)
            );
            assert_eq!(entry.header().mode()?, mode);
            let mut data = Vec::new();
            entry.read_to_end(&mut data)?;
            match name {
                "redboard.png" => assert_eq!(
                    image::load_from_memory(&data)?.to_rgba8().into_raw(),
                    brand::rgba(256)
                ),
                "install.sh" => assert!(data.starts_with(b"#!/bin/sh\n")),
                _ => assert_eq!(data, fs::read(current.join(name))?),
            }
        }
        assert!(entries.next().is_none());
        Ok(())
    }

    #[test]
    fn missing_binary_keeps_the_previous_release() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let releases = tmp.path().join("releases");
        let version = Version::new(1, 2, 3);
        let binary = tmp.path().join("binary");
        fs::write(&binary, b"previous")?;
        let old = package(&releases, &version, &binary, &binary)?;
        fs::write(&binary, b"new")?;
        assert!(package(&releases, &version, &binary, &tmp.path().join("missing")).is_err());
        assert_eq!(fs::read(old.join("redboard.exe"))?, b"previous");
        assert_eq!(fs::read_dir(releases)?.count(), 1);
        Ok(())
    }
}
