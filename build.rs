//! Stamps the build with what it was built from, so a running window can name its own commit.
//! Cargo hands the binary only the crate version, which says nothing while every build is `0.1.0`;
//! git names the commit, and a source tree without git falls back to what CI already knows.

use std::process::Command;

fn main() {
    println!("cargo:rustc-env=OSPREY_BUILD_ID={}", build_id());
    println!("cargo:rustc-env=OSPREY_COMMIT_TIME={}", commit_time());
}

/// The commit this build was made from: the nearest tag and the distance to it, or the short hash
/// when no tag is in reach, with `-dirty` when the tree carried uncommitted changes.
fn build_id() -> String {
    git(&["describe", "--tags", "--always", "--dirty"])
        .or_else(|| {
            std::env::var("GITHUB_SHA")
                .ok()
                .map(|sha| sha.chars().take(7).collect())
        })
        .unwrap_or_else(|| "unknown".to_owned())
}

/// When that commit was made, as the commit itself records it, offset included.
fn commit_time() -> String {
    git(&[
        "log",
        "-1",
        "--format=%cd",
        "--date=format:%Y-%m-%d %H:%M %z",
    ])
    .filter(|time| time.len() >= "2026-01-01 00:00 +0000".len())
    .unwrap_or_else(|| "unknown".to_owned())
}

/// stdout of `git` with `args`, trimmed; None when git is absent, failed, or said nothing.
fn git(args: &[&str]) -> Option<String> {
    let output = Command::new("git").args(args).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8(output.stdout).ok()?.trim().to_owned();
    (!text.is_empty()).then_some(text)
}
