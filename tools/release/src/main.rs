//! Build both desktop targets, then publish a complete version as one directory.
use anyhow::{bail, ensure, Context, Result};
use semver::Version;
use std::{
    env,
    fs::{self, File},
    io,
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
    println!("Building Redboard v{version} for Windows and Linux");
    let windows = build(WINDOWS, "redboard.exe")?;
    let linux = build(LINUX, "redboard")?;
    ensure!(
        read_version()? == version,
        "VERSION changed during the build. Please rebuild."
    );
    let output = package(Path::new("releases"), &version, &windows, &linux)?;
    println!("Release ready in {}", output.display());
    Ok(())
}

fn read_version() -> Result<Version> {
    let text = fs::read_to_string("VERSION").context("Cannot read VERSION")?;
    Version::parse(text.trim()).context("VERSION must contain a version such as 0.1.0")
}

fn build(target: &str, name: &str) -> Result<PathBuf> {
    let mut cargo = Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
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
    let archive = File::create(next.join(format!("Redboard-{version}.zip")))?;
    let mut zip = ZipWriter::new(archive);
    for (name, mode) in [
        ("redboard.exe", 0o755),
        ("redboard", 0o755),
        ("VERSION", 0o644),
    ] {
        let options = SimpleFileOptions::default()
            .compression_method(CompressionMethod::Deflated)
            // Windows otherwise labels the entries as DOS, hiding Linux execute bits.
            .system(zip::System::Unix)
            .unix_permissions(mode);
        zip.start_file(name, options)?;
        io::copy(&mut File::open(next.join(name))?, &mut zip)?;
    }
    zip.finish()?.sync_all()?;

    // Keep the old release until both binaries and the closed ZIP are ready.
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
    fn rebuild_replaces_only_current_version_and_refreshes_zip() -> Result<()> {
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
        let mut zip = ZipArchive::new(File::open(current.join("Redboard-0.2.0-rc.1.zip"))?)?;
        assert_eq!(zip.len(), 3);
        for name in ["redboard.exe", "redboard", "VERSION"] {
            let mut entry = zip.by_name(name)?;
            let mut bytes = Vec::new();
            entry.read_to_end(&mut bytes)?;
            assert_eq!(bytes, fs::read(current.join(name))?);
            if name == "redboard" {
                assert_eq!(entry.unix_mode().unwrap_or_default() & 0o777, 0o755);
            }
        }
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
