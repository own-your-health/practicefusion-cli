//! The command tree (piekstra-cli/1).

use std::path::PathBuf;

use clap::{Parser, Subcommand};
use clap_complete::Shell;
use pk_cli_core::CommonArgs;
use pk_cli_selfupdate::SelfUpdateArgs;

pub const BIN: &str = "practicefusion";

/// The environment's fallback for --profile.
pub const PROFILE_ENV: &str = "PRACTICEFUSION_PROFILE";

/// Practice Fusion's patient portal (Patient Fusion): a patient's own
/// records as health-records/v1 for a records store. Read-only; unofficial,
/// not affiliated with or endorsed by Practice Fusion. The sign-in and the
/// records are not built yet (docs/api.md).
#[derive(Parser, Debug)]
#[command(name = BIN, version, long_version = pk_cli_core::version!(), about, long_about = None)]
pub struct Cli {
    #[command(flatten)]
    pub common: CommonArgs,

    /// Override the config file location.
    #[arg(long, global = true, value_name = "PATH")]
    pub config: Option<PathBuf>,

    /// The login to use: a profile added with `practicefusion profiles add
    /// <NAME>`. There is no default profile.
    #[arg(long, global = true, env = PROFILE_ENV, value_name = "NAME")]
    pub profile: Option<String>,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// The logins: one profile per Patient Fusion account (profile-list/v1).
    #[command(subcommand)]
    Profiles(ProfilesCmd),
    /// Update to the latest release from GitHub.
    SelfUpdate(SelfUpdateArgs),
    /// Print a shell completion script.
    Completions { shell: Shell },
    /// Machine-readable capability discovery (cli-info/v1).
    Info,
}

#[derive(Subcommand, Debug)]
pub enum ProfilesCmd {
    /// The configured profiles, by name (profile-list/v1).
    #[command(visible_alias = "ls")]
    List,
    /// Add a profile: 1 to 32 lowercase letters, digits, `-` or `_`,
    /// starting with a letter or a digit (profile-add/v1).
    Add { name: String },
    /// Remove a profile (profile-remove/v1). Asks first; without a terminal
    /// it needs --force (exit 6).
    Remove {
        name: String,
        /// Do not ask.
        #[arg(long)]
        force: bool,
    },
}
