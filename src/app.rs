//! The commands.

use clap::parser::ValueSource;
use clap::{ArgMatches, CommandFactory, FromArgMatches};
use pk_cli_config::profile::{ProfileName, Profiles};
use pk_cli_config::ConfigStore;
use pk_cli_core::info::{AuthInfo, CliInfo};
use pk_cli_core::{output, CliError};
use pk_cli_selfupdate::Updater;
use serde::{Deserialize, Serialize};
use serde_json::json;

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

/// Which flags came from the command line rather than the environment.
#[derive(Debug, Default, Clone, Copy)]
pub struct Given {
    pub profile_flag: bool,
}

impl Given {
    pub fn of(matches: &ArgMatches) -> Given {
        let mut m = Some(matches);
        let mut profile_flag = false;
        while let Some(level) = m {
            if level.try_get_raw("profile").ok().flatten().is_some()
                && level.value_source("profile") == Some(ValueSource::CommandLine)
            {
                profile_flag = true;
            }
            m = level.subcommand().map(|(_, sub)| sub);
        }
        Given { profile_flag }
    }
}

struct Ctx<'a> {
    cli: &'a Cli,
    given: Given,
    store: ConfigStore,
}

impl Ctx<'_> {
    fn json(&self) -> bool {
        self.cli.common.json
    }

    fn note(&self, msg: &str) {
        if !self.cli.common.quiet {
            eprintln!("{msg}");
        }
    }

    fn config(&self) -> Result<Config, CliError> {
        self.store.load()
    }

    /// For a command that needs no sign-in: `--profile` on its command line
    /// is exit 2, and `PRACTICEFUSION_PROFILE` is not read.
    fn no_profile(&self, command: &str) -> Result<(), CliError> {
        if self.given.profile_flag {
            return Err(CliError::Usage(format!(
                "`{BIN} {command}` needs no sign-in and takes no --profile"
            )));
        }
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
    let matches = Cli::command().get_matches();
    let cli = Cli::from_arg_matches(&matches).unwrap_or_else(|e| e.exit());
    let given = Given::of(&matches);
    if let Err(e) = run(&cli, given) {
        std::process::exit(output::fail(&e, cli.common.json));
    }
}

/// One command.
pub fn run(cli: &Cli, given: Given) -> Result<(), CliError> {
    let ctx = Ctx {
        cli,
        given,
        store: ConfigStore::new(BIN).with_override(cli.config.clone()),
    };
    match &cli.command {
        Command::Profiles(cmd) => {
            ctx.no_profile("profiles")?;
            profiles_cmd(&ctx, cmd)
        }
        Command::SelfUpdate(args) => {
            ctx.no_profile("self-update")?;
            Updater {
                repo: REPO.into(),
                binary: BIN.into(),
                target: env!("BUILD_TARGET").into(),
                current: env!("CARGO_PKG_VERSION").into(),
            }
            .run(args, ctx.json(), cli.common.quiet)
        }
        Command::Completions { shell } => {
            ctx.no_profile("completions")?;
            clap_complete::generate(*shell, &mut Cli::command(), BIN, &mut std::io::stdout());
            Ok(())
        }
        Command::Info => {
            ctx.no_profile("info")?;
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

fn profiles_cmd(ctx: &Ctx, cmd: &ProfilesCmd) -> Result<(), CliError> {
    match cmd {
        ProfilesCmd::List => {
            let cfg = ctx.config()?;
            let list = cfg.profiles.list();
            if ctx.json() {
                output::json(&serde_json::to_value(&list).unwrap_or_default());
            } else if list.profiles.is_empty() {
                ctx.note(&format!(
                    "no profiles: `{BIN} profiles add <NAME>`, one per Patient Fusion account"
                ));
            } else {
                for p in &list.profiles {
                    println!("{}", p.name);
                }
            }
            Ok(())
        }
        ProfilesCmd::Add { name } => {
            let name = ProfileName::parse(name)?;
            let mut cfg = ctx.config()?;
            let added = cfg.profiles.add(name.clone());
            if added {
                ctx.store.save(&cfg)?;
            }
            output::emit(
                ctx.json(),
                "profile-add",
                json!({ "profile": name.as_str(), "added": added }),
                |_| {
                    ctx.note(&if added {
                        format!("added profile {name}")
                    } else {
                        format!("profile {name} is already configured")
                    })
                },
            );
            Ok(())
        }
        ProfilesCmd::Remove { name, force } => {
            let name = ProfileName::parse(name)?;
            pk_cli_core::confirm::require_confirmable(*force, ctx.cli.common.interactive(), "remove a profile")?;
            let mut cfg = ctx.config()?;
            if !cfg.profiles.contains(&name) {
                return Err(CliError::NotFound(format!("no profile `{name}`"))
                    .with_remedy(format!("`{BIN} profiles list` shows the configured ones")));
            }
            pk_cli_core::confirm::confirm(*force, &format!("Remove profile {name}?"))?;
            cfg.profiles.remove(&name);
            ctx.store.save(&cfg)?;
            output::emit(
                ctx.json(),
                "profile-remove",
                json!({ "profile": name.as_str() }),
                |_| ctx.note(&format!("removed profile {name}")),
            );
            Ok(())
        }
    }
}
