//! The installed binary's surface: help, exit codes, the error document,
//! `info`, completions and the profiles. Offline and hermetic: each test has
//! its own config folder, and nothing reads the keychain.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use assert_cmd::Command;
use predicates::prelude::*;
use serde_json::Value;

static N: AtomicUsize = AtomicUsize::new(0);

struct T {
    dir: PathBuf,
}

impl T {
    fn new() -> T {
        let dir = std::env::temp_dir().join(format!(
            "practicefusion-surface-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::SeqCst)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        T { dir }
    }

    fn cmd(&self) -> Command {
        let mut c = Command::cargo_bin("practicefusion").unwrap();
        c.env("XDG_CONFIG_HOME", self.dir.join("config"))
            .env("XDG_DATA_HOME", self.dir.join("data"))
            .env("HOME", self.dir.join("home"))
            .arg("--config")
            .arg(self.dir.join("config.json"));
        c
    }

    fn json(&self, args: &[&str]) -> (i32, Value) {
        let out = self.cmd().args(args).arg("--json").output().unwrap();
        let v = serde_json::from_slice(&out.stdout).unwrap_or(Value::Null);
        (out.status.code().unwrap_or(-1), v)
    }
}

impl Drop for T {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

#[test]
fn every_command_has_help() {
    let t = T::new();
    for c in [
        &[][..],
        &["profiles"],
        &["profiles", "list"],
        &["profiles", "add"],
        &["profiles", "remove"],
        &["profiles", "rename"],
        &["profiles", "leftovers"],
        &["self-update"],
        &["completions"],
        &["info"],
    ] {
        t.cmd().args(c).arg("--help").assert().success();
    }
    t.cmd()
        .arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::starts_with("practicefusion "));
}

#[test]
fn info_names_the_profiles_and_the_login() {
    let t = T::new();
    let (code, v) = t.json(&["info"]);
    assert_eq!(code, 0);
    assert_eq!(v["schema"], "cli-info/v1");
    assert_eq!(v["name"], "practicefusion");
    assert_eq!(v["auth"]["method"], "oauth");
    let text = v.to_string();
    for want in ["health-records/v1", "documents/v1", "login-profiles"] {
        assert!(text.contains(want), "{want}: {text}");
    }
}

#[test]
fn completions_and_no_color() {
    let t = T::new();
    for shell in ["bash", "zsh", "fish"] {
        t.cmd().args(["completions", shell]).assert().success();
    }
    t.cmd().env("NO_COLOR", "1").arg("info").assert().success();
}

#[test]
fn usage_errors_are_exit_2_with_the_error_document() {
    let t = T::new();
    let (code, v) = t.json(&["profiles", "add", "Not A Name"]);
    assert_eq!(code, 2);
    assert_eq!(v["error"]["code"], "usage", "{v}");
    t.cmd().args(["info", "--profile", "adult1"]).assert().code(2);
    t.cmd()
        .args(["profiles", "list", "--profile", "adult1"])
        .assert()
        .code(2);
    t.cmd()
        .args(["completions", "bash", "--profile", "adult1"])
        .assert()
        .code(2);
    t.cmd().args(["self-update", "--profile", "x"]).assert().code(2);
}

#[test]
fn profiles_are_added_listed_and_removed() {
    let t = T::new();
    let (code, v) = t.json(&["profiles", "list"]);
    assert_eq!(code, 0);
    assert_eq!(v["schema"], "profile-list/v1");
    let (code, v) = t.json(&["profiles", "add", "adult1"]);
    assert_eq!(code, 0);
    assert_eq!(v["schema"], "profile-change/v1");
    assert_eq!(v["action"], "added");
    let (code, _) = t.json(&["profiles", "add", "adult1"]);
    assert_eq!(code, 2, "adding a configured profile");
    let (_, v) = t.json(&["profiles", "list"]);
    assert!(v.to_string().contains("\"adult1\""), "{v}");
    // Removing asks, and without a terminal needs --force.
    t.cmd().args(["profiles", "remove", "adult1"]).assert().code(6);
    let (code, v) = t.json(&["profiles", "remove", "adult1", "--force"]);
    assert_eq!(code, 0);
    assert_eq!(v["schema"], "profile-change/v1");
    t.cmd()
        .args(["profiles", "remove", "adult1", "--force"])
        .assert()
        .code(2);
    // A rename moves the entry, and nothing picks a profile from the environment.
    t.json(&["profiles", "add", "adult2"]);
    let (code, _) = t.json(&["profiles", "rename", "adult2", "home"]);
    assert_eq!(code, 0);
    let (_, v) = t.json(&["profiles", "list"]);
    assert!(v.to_string().contains("\"home\""), "{v}");
    assert!(!v.to_string().contains("\"adult2\""), "the old name stays: {v}");
    // Onto a name that is there, and from one that is not: exit 2.
    t.json(&["profiles", "add", "adult3"]);
    assert_eq!(t.json(&["profiles", "rename", "home", "adult3"]).0, 2);
    assert_eq!(t.json(&["profiles", "rename", "adult9", "adult8"]).0, 2);
    // Nothing is kept for a profile but its entry: no leftovers.
    let (code, v) = t.json(&["profiles", "leftovers"]);
    assert_eq!(code, 0);
    assert_eq!(v["schema"], "profile-leftovers/v1");
    assert_eq!(v["leftovers"], serde_json::json!([]), "{v}");
    t.cmd()
        .env("PRACTICEFUSION_PROFILE", "home")
        .args(["profiles", "list"])
        .assert()
        .success();
}
