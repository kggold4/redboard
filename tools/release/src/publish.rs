//! Git tracks the source and version. GitHub Releases hosts the two downloads.
use super::asset_names;
use anyhow::{ensure, Context, Result};
use semver::Version;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{fs, io, path::Path, process::Command};

const FILES: [&str; 3] = ["VERSION", "Cargo.toml", "Cargo.lock"];

pub struct Release {
    repo: String,
    branch: String,
    head: String,
    version: Version,
    next: Version,
    edits: [String; 3],
}

fn run(program: &str, args: &[&str]) -> Result<String> {
    let output = Command::new(program)
        .args(args)
        .output()
        .with_context(|| format!("Could not run {program}. Check the release prerequisites."))?;
    ensure!(
        output.status.success(),
        "{program} {} failed. {}",
        args[0],
        String::from_utf8_lossy(&output.stderr).trim()
    );
    Ok(String::from_utf8(output.stdout)?.trim().to_owned())
}

fn git(args: &[&str]) -> Result<String> {
    run("git", args)
}

fn repository(remote: &str) -> Result<&str> {
    let path = [
        "https://github.com/",
        "git@github.com:",
        "ssh://git@github.com/",
    ]
    .iter()
    .find_map(|prefix| remote.strip_prefix(prefix))
    .context("Expected origin to point to a GitHub repository over HTTPS or SSH")?
    .trim_end_matches('/');
    let repo = path.strip_suffix(".git").unwrap_or(path);
    ensure!(
        repo.split('/').count() == 2
            && repo.split('/').all(|s| !matches!(s, "" | "." | "..")
                && s.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))),
        "Invalid GitHub repository name"
    );
    Ok(repo)
}

fn source() -> Result<(String, String, String)> {
    ensure!(
        git(&["status", "--porcelain", "--untracked-files=normal"])?.is_empty(),
        "Commit or stash changes before publishing. The source must match the release tag."
    );
    let branch = git(&["symbolic-ref", "--short", "HEAD"])?;
    let head = git(&["rev-parse", "HEAD"])?;
    let repo = repository(&git(&["remote", "get-url", "--push", "--all", "origin"])?)?.to_owned();
    ensure!(
        repository(&git(&["remote", "get-url", "origin"])?)? == repo,
        "Origin's fetch and push repositories differ"
    );
    Ok((repo, branch, head))
}

fn next_patch(version: &Version) -> Result<Version> {
    Ok(Version::new(
        version.major,
        version.minor,
        version
            .patch
            .checked_add(1)
            .context("Patch version overflow")?,
    ))
}

// Only the app package changes. Leave dependencies and the helper version alone.
fn updated(text: &str, version: &Version, next: &Version) -> Result<String> {
    let stanza = |v: &Version| format!("name = \"redboard\"\nversion = \"{v}\"");
    let old = stanza(version);
    ensure!(text.matches(&old).count() == 1,
        "Expected one redboard package at {version}. Synchronize VERSION, Cargo.toml and Cargo.lock.");
    Ok(text.replacen(&old, &stanza(next), 1))
}

fn checksum(path: &Path) -> Result<String> {
    let mut hash = Sha256::new();
    io::copy(&mut fs::File::open(path)?, &mut hash)?;
    Ok(format!("sha256:{:x}", hash.finalize()))
}

fn verify(response: &Value, tag: &str, expected: &[(String, String)]) -> Result<()> {
    ensure!(
        response["draft"] == false && response["tag_name"] == tag,
        "GitHub has not confirmed a published release for {tag}"
    );
    let assets = response["assets"]
        .as_array()
        .context("Missing GitHub assets")?;
    for (name, digest) in expected {
        ensure!(
            assets.iter().any(|asset| asset["name"] == *name
                && asset["state"] == "uploaded"
                && asset["digest"] == *digest),
            "GitHub did not confirm the expected SHA-256 for {name}"
        );
    }
    Ok(())
}

impl Release {
    pub fn prepare(version: &Version) -> Result<Self> {
        let (repo, branch, head) = source()?;
        let next = next_patch(version)?;
        let edits = [
            format!("{next}\n"),
            updated(&fs::read_to_string(FILES[1])?, version, &next)?,
            updated(&fs::read_to_string(FILES[2])?, version, &next)?,
        ];
        let tag = format!("refs/tags/v{version}");
        ensure!(
            git(&["tag", "--list", &format!("v{version}")])?.is_empty()
                && git(&["ls-remote", "--tags", "origin", &tag])?.is_empty(),
            "Tag v{version} already exists. Check the existing release before proceeding."
        );
        let permission = run(
            "gh",
            &[
                "repo",
                "view",
                &format!("github.com/{repo}"),
                "--json",
                "viewerPermission",
                "--jq",
                ".viewerPermission",
            ],
        )
        .context("Check GitHub CLI authentication with gh auth status")?;
        ensure!(
            matches!(permission.as_str(), "ADMIN" | "MAINTAIN" | "WRITE"),
            "Write access to {repo} is required to publish"
        );
        println!("Publishing {repo} v{version} from {branch} at {head}");
        Ok(Self {
            repo,
            branch,
            head,
            version: version.clone(),
            next,
            edits,
        })
    }

    fn unchanged(&self) -> Result<()> {
        let (repo, branch, head) = source()?;
        ensure!(
            repo == self.repo && branch == self.branch && head == self.head,
            "Origin, branch or commit changed during the release"
        );
        Ok(())
    }

    pub fn publish(self, folder: &Path) -> Result<()> {
        let tag = format!("v{}", self.version);
        let repo = &self.repo;
        let mut expected = Vec::new();
        for name in asset_names(&self.version) {
            let digest = checksum(&folder.join(&name))?;
            expected.push((name, digest));
        }
        self.unchanged()?;
        let dest = format!("refs/heads/{}", self.branch);
        git(&["push", "origin", &format!("{}:{dest}", self.head)])?;

        // gh creates a draft, uploads both files and publishes it at the exact
        // commit. No pre-pushed tag or force push is needed.
        let windows = folder.join(&expected[0].0);
        let linux = folder.join(&expected[1].0);
        let mut args = vec!["release", "create", &tag, "--repo"];
        let github = format!("github.com/{repo}");
        let title = format!("Redboard {tag}");
        args.extend([
            github.as_str(),
            "--target",
            &self.head,
            "--title",
            &title,
            "--notes",
            include_str!("../release-notes.md"),
            windows.to_str().context("Invalid ZIP path")?,
            linux.to_str().context("Invalid tarball path")?,
        ]);
        if !self.version.pre.is_empty() {
            args.push("--prerelease");
        }
        println!(
            "{}",
            run("gh", &args).context(
                "Check GitHub for an incomplete draft before retrying. Version unchanged."
            )?
        );
        let response = run(
            "gh",
            &[
                "api",
                "--hostname",
                "github.com",
                &format!("repos/{repo}/releases/tags/{tag}"),
            ],
        )?;
        verify(&serde_json::from_str(&response)?, &tag, &expected)?;
        let reference = format!("refs/tags/{tag}");
        git(&[
            "fetch",
            "--no-tags",
            "origin",
            &format!("{reference}:{reference}"),
        ])?;
        ensure!(
            git(&["rev-parse", &format!("{reference}^{{commit}}")])? == self.head,
            "Published tag points to a different commit"
        );
        println!(
            "Verified {tag} and both SHA-256 digests. Advancing to {}.",
            self.next
        );
        self.unchanged()?;
        for (name, text) in FILES.into_iter().zip(self.edits) {
            fs::write(name, text)?;
        }
        let message = format!("Start Redboard {}", self.next);
        git(&[
            "commit", "--only", "-m", &message, "--", FILES[0], FILES[1], FILES[2],
        ])
        .context("Release published. Finish committing the version change manually.")?;
        git(&["push", "origin", &format!("HEAD:{dest}")]).context(
            "Release published. Push the local version commit after resolving the Git error.",
        )?;
        println!("Pushed {} to {}", self.next, self.branch);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn version_bump_only_updates_the_redboard_stanza() -> Result<()> {
        let version = Version::new(0, 1, 0);
        let next = next_patch(&version)?;
        assert_eq!(next, Version::new(0, 1, 1));
        let lock =
            "name = \"redboard\"\nversion = \"0.1.0\"\n\nname = \"dep\"\nversion = \"0.1.0\"";
        assert_eq!(
            updated(lock, &version, &next)?,
            lock.replacen("0.1.0", "0.1.1", 1)
        );
        assert!(updated(lock, &next, &version).is_err());
        assert!(next_patch(&Version::new(0, 0, u64::MAX)).is_err());
        Ok(())
    }

    #[test]
    fn only_a_published_tag_with_both_digests_can_advance() {
        let mut response = json!({"tag_name":"v1","draft":false,"assets":[
            {"name":"linux","state":"uploaded","digest":"A"},
            {"name":"win","state":"uploaded","digest":"B"}]});
        let expected = [("win".into(), "B".into()), ("linux".into(), "A".into())];
        assert!(verify(&response, "v1", &expected).is_ok());
        assert!(verify(&response, "v2", &expected).is_err());
        for (pointer, value) in [
            ("/draft", json!(true)),
            ("/assets/1/digest", json!("C")),
            ("/assets/0/state", json!("new")),
            ("/assets/1", Value::Null),
        ] {
            let original = response.pointer_mut(pointer).unwrap().take();
            *response.pointer_mut(pointer).unwrap() = value;
            assert!(verify(&response, "v1", &expected).is_err());
            *response.pointer_mut(pointer).unwrap() = original;
        }
    }

    #[test]
    fn release_destination_comes_from_origin() {
        for url in [
            "https://github.com/owner/repo.git",
            "git@github.com:owner/repo.git",
            "ssh://git@github.com/owner/repo",
        ] {
            assert_eq!(repository(url).unwrap(), "owner/repo");
        }
        assert!(repository("https://github.com.example/owner/repo").is_err());
        assert!(repository("https://github.com/owner/repo/other").is_err());
    }
}
