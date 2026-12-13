//! The commands.

use clap::{CommandFactory, Parser};
use pk_cli_config::profile::command::{run_without_adopt, update_in, Change, ProfileHost};
use pk_cli_config::profile::leftovers::{Leftover, Leftovers, LeftoversArgs};
use pk_cli_config::profile::Profiles;
use pk_cli_config::ConfigStore;
use pk_cli_core::info::{AuthInfo, CliInfo};
use pk_cli_core::{output, CliError};
use pk_cli_selfupdate::Updater;
use serde::{Deserialize, Serialize};

use crate::cli::*;

const REPO: &str = "own-your-health/practicefusion-cli";
/// `info`'s profiles: health-records/v1 and documents/v1.
pub const PROFILES: &[&str] = &[pk_med_records::PROFILE, pk_cli_documents::PROFILE];

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Config {
    /// The logins, one per Patient Fusion account (`practicefusion profiles
    /// add <NAME>`).
    #[serde(default, skip_serializing_if = "Profiles::is_empty")]
    pub profiles: Profiles,
}

struct Ctx<'a> {
    cli: &'a Cli,
    store: ConfigStore,
}

impl Ctx<'_> {
    fn json(&self) -> bool {
        self.cli.common.json
    }

    fn config(&self) -> Result<Config, CliError> {
        self.store.load()
    }
}

/// What cli-common's `profiles` commands ask of practicefusion. Nothing is kept
/// for a profile yet but its config entry.
struct Host<'a>(&'a Ctx<'a>);

impl ProfileHost for Host<'_> {
    type Help = Help;
    fn bin(&self) -> &str {
        BIN
    }
    fn load(&self) -> Result<Profiles, CliError> {
        Ok(self.0.config()?.profiles)
    }
    fn save(&self, profiles: &Profiles) -> Result<(), CliError> {
        self.update(&mut |now| {
            *now = profiles.clone();
            Ok(())
        })
    }
    fn update(&self, change: Change<'_>) -> Result<(), CliError> {
        update_in(&self.0.store, |c: &mut Config| &mut c.profiles, change)
    }
    fn leftovers(&self, _: &LeftoversArgs, _: &mut Leftovers) -> Result<(), CliError> {
        Ok(())
    }
    fn remove_leftover(&self, _: &Leftover) -> Result<(), CliError> {
        Ok(())
    }
}

pub fn main() {
    // A reader that closes the pipe early (`practicefusion info | head`)
    // ends the process quietly, as it does any Unix tool.
    #[cfg(unix)]
    // SAFETY: called first, before any thread starts; it only resets the
    // disposition Rust's runtime set for SIGPIPE back to the default.
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL);
    }
    let cli = Cli::parse();
    if let Err(e) = run(&cli) {
        std::process::exit(output::fail(&e, cli.common.json));
    }
}

/// One command.
pub fn run(cli: &Cli) -> Result<(), CliError> {
    // No command uses a sign-in yet: each refuses `--profile`.
    let command = match &cli.command {
        Command::Profiles(_) => "profiles",
        Command::SelfUpdate(_) => "self-update",
        Command::Completions { .. } => "completions",
        Command::Info => "info",
    };
    pk_med_records::refuse_profile(cli.profile.profile.as_deref(), BIN, command)?;
    let ctx = Ctx {
        cli,
        store: ConfigStore::new(BIN).with_override(cli.config.clone()),
    };
    match &cli.command {
        Command::Profiles(ProfilesCmd::Shared(cmd)) => run_without_adopt(cmd, &Host(&ctx), &cli.common),
        Command::SelfUpdate(args) => Updater {
            repo: REPO.into(),
            binary: BIN.into(),
            target: env!("BUILD_TARGET").into(),
            current: env!("CARGO_PKG_VERSION").into(),
        }
        .run(args, ctx.json(), cli.common.quiet),
        Command::Completions { shell } => {
            clap_complete::generate(*shell, &mut Cli::command(), BIN, &mut std::io::stdout());
            Ok(())
        }
        Command::Info => {
            let info = CliInfo::new(
                BIN,
                env!("CARGO_PKG_VERSION"),
                &format!("https://github.com/{REPO}"),
                AuthInfo {
                    required: true,
                    method: "oauth".into(),
                    login_hint: None,
                },
                &["profiles", pk_med_records::LOGIN_PROFILES],
            )
            .with_profiles(PROFILES)
            .with_build(pk_cli_core::build_info!());
            output::json(&serde_json::to_value(&info).expect("CliInfo serializes"));
            Ok(())
        }
    }
}
