//! The command tree (piekstra-cli/1).

use std::path::PathBuf;

use clap::{Parser, Subcommand};
use clap_complete::Shell;
use pk_cli_config::profile::command::ProfilesWithoutAdopt;
use pk_cli_config::profile::{FlagHelp, ProfileFlag};
use pk_cli_core::CommonArgs;
use pk_cli_selfupdate::SelfUpdateArgs;

pub const BIN: &str = "practicefusion";

/// What `--profile`'s help says.
pub struct Help;

impl FlagHelp for Help {
    const ABOUT: &'static str = "The login to use, one per Patient Fusion account. No command uses a sign-in yet, so \
         every one refuses it. There is no default.";
    const SIGN_IN: &'static str = "profiles add <NAME>";
}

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

    #[command(flatten)]
    pub profile: ProfileFlag<Help>,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// The logins, one per Patient Fusion account: list, add, rename and
    /// remove them (profile-list/v1, profile-change/v1).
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
    #[command(flatten)]
    Shared(ProfilesWithoutAdopt),
}
