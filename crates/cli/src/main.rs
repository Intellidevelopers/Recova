use clap::{CommandFactory, Parser, Subcommand, ValueEnum};
use recova_core as core;
use recova_security::{secret, Error, Result, Zeroizing};
use recova_tui as ui;
use std::{
    io::{self, IsTerminal, Write},
    path::PathBuf,
    process::ExitCode,
    time::Instant,
};
#[derive(Clone, Copy, ValueEnum)]
enum Format {
    Table,
    Json,
    Csv,
    Text,
}
impl Format {
    fn name(self) -> &'static str {
        match self {
            Self::Table => "table",
            Self::Text => "text",
            Self::Csv => "csv",
            Self::Json => "json",
        }
    }
}
#[derive(Parser)]
#[command(
    name = "recova",
    version,
    about = "Offline wallet recovery and verification"
)]
struct Cli {
    #[arg(long, global = true, value_enum)]
    format: Option<Format>,
    #[arg(long, global = true)]
    no_color: bool,
    #[arg(long, global = true)]
    non_interactive: bool,
    #[command(subcommand)]
    command: Option<Cmd>,
}
#[derive(Subcommand)]
enum Cmd {
    /// Choose a recovery operation based on the material you have.
    Recover,
    /// Check the words and checksum of a recovery phrase.
    Mnemonic {
        #[command(subcommand)]
        action: Mnemonic,
    },
    /// Inspect or authenticate a local wallet backup.
    Wallet {
        #[command(subcommand)]
        action: Wallet,
    },
    /// Derive one public address from a phrase and optional passphrase.
    Derive {
        network: String,
        #[arg(long, default_value_t = 0)]
        index: u32,
        #[arg(long)]
        purpose: Option<u32>,
        #[arg(long)]
        passphrase: bool,
    },
    /// Check address syntax or compare a known address with a phrase.
    Address {
        #[command(subcommand)]
        action: Address,
    },
    /// List supported network identifiers.
    Chains,
    /// List supported wallet standards.
    Standards,
    /// Run a local cryptographic reference check.
    Doctor,
    /// Read, set or reset display preferences.
    Config {
        #[command(subcommand)]
        action: Option<Config>,
    },
    /// Generate a shell completion script.
    Completions { shell: clap_complete::Shell },
}
#[derive(Subcommand)]
enum Config {
    Set {
        #[arg(value_enum)]
        default_format: Format,
    },
    Reset,
}
#[derive(Subcommand)]
enum Mnemonic {
    Validate,
}
#[derive(Subcommand)]
enum Wallet {
    Inspect {
        file: PathBuf,
    },
    Unlock {
        file: PathBuf,
        #[arg(long, default_value_t=512,value_parser=clap::value_parser!(u32).range(1..=512))]
        memory_mib: u32,
    },
}
#[derive(Subcommand)]
enum Address {
    Validate {
        network: String,
        address: String,
    },
    Verify {
        network: String,
        address: String,
        #[arg(long, default_value_t = 20)]
        count: u32,
        #[arg(long, default_value_t=1,value_parser=clap::value_parser!(u32).range(1..=8))]
        workers: u32,
        #[arg(long)]
        passphrase: bool,
    },
}
fn pref() -> Result<PathBuf> {
    Ok(directories::ProjectDirs::from("", "RECOVA", "recova")
        .ok_or(Error::Io)?
        .config_dir()
        .join("format"))
}
fn preference() -> Result<Format> {
    match std::fs::read_to_string(pref()?) {
        Ok(s) => Format::from_str(s.trim(), false).map_err(|_| Error::Invalid),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Format::Table),
        _ => Err(Error::Io),
    }
}
fn set(f: Format) -> Result<()> {
    let p = pref()?;
    let d = p.parent().ok_or(Error::Io)?;
    std::fs::create_dir_all(d).map_err(|_| Error::Io)?;
    let mut tmp = tempfile::NamedTempFile::new_in(d).map_err(|_| Error::Io)?;
    tmp.write_all(f.name().as_bytes()).map_err(|_| Error::Io)?;
    tmp.persist(p).map_err(|_| Error::Io)?;
    Ok(())
}
fn menu() -> Result<Cmd> {
    let opts = [
        "Guided wallet recovery",
        "Validate recovery phrase",
        "Inspect wallet backup",
        "Identify derivation path",
        "Verify wallet address",
        "Wallet formats and standards",
        "System diagnostics",
        "Settings and preferences",
        "Help",
        "Exit",
    ];
    match ui::dashboard(&opts)? {
        0 => Ok(Cmd::Recover),
        1 => Ok(Cmd::Mnemonic {
            action: Mnemonic::Validate,
        }),
        2 => backup(false),
        3 | 4 => verification(),
        5 => Ok(Cmd::Standards),
        6 => Ok(Cmd::Doctor),
        7 => {
            let i = ui::choose("Default report format", &["Table", "JSON", "CSV", "Text"])?;
            Ok(Cmd::Config {
                action: Some(Config::Set {
                    default_format: [Format::Table, Format::Json, Format::Csv, Format::Text][i],
                }),
            })
        }
        8 => {
            Cli::command().print_long_help().map_err(|_| Error::Io)?;
            Err(Error::Cancel)
        }
        _ => Err(Error::Cancel),
    }
}
fn backup(unlock: bool) -> Result<Cmd> {
    let file = ui::input("Local backup path")?.into();
    Ok(Cmd::Wallet {
        action: if unlock {
            Wallet::Unlock {
                file,
                memory_mib: 512,
            }
        } else {
            Wallet::Inspect { file }
        },
    })
}
fn verification() -> Result<Cmd> {
    let network = core::NETWORKS[ui::choose("Wallet network", core::NETWORKS)?].into();
    let address = ui::input("Known public address")?;
    let passphrase = ui::choose("BIP39 passphrase", &["Empty (default)", "Enter passphrase"])? == 1;
    Ok(Cmd::Address {
        action: Address::Verify {
            network,
            address,
            count: 20,
            workers: 1,
            passphrase,
        },
    })
}
fn run(c: Cmd, interactive: bool) -> Result<core::Report> {
    let read = |label: &str| {
        if interactive {
            secret(label)
        } else {
            Err(Error::Io)
        }
    };
    let pass = |yes| {
        if yes {
            read("BIP39 passphrase: ")
        } else {
            Ok(Zeroizing::new(String::new()))
        }
    };
    match c {
        Cmd::Recover => {
            if !interactive {
                return Err(Error::Io);
            }
            let next=match ui::choose("What do you have?",&["Recovery phrase - check checksum","Phrase and public address - find matching path","Backup - inspect format","Web3 v3 backup and password - authenticate","Public address only"])?{0=>Cmd::Mnemonic{action:Mnemonic::Validate},1=>verification()?,2=>backup(false)?,3=>backup(true)?,_=>return Ok(core::row("next action","Locate your recovery phrase or wallet backup. A public address alone cannot restore spending access."))};
            run(next, true)
        }
        Cmd::Mnemonic { .. } => core::mnemonic(&read("Recovery phrase: ")?),
        Cmd::Wallet { action } => match action {
            Wallet::Inspect { file } => core::inspect(&file),
            Wallet::Unlock { file, memory_mib } => {
                core::unlock(&file, &read("Keystore password: ")?, memory_mib)
            }
        },
        Cmd::Derive {
            network,
            index,
            purpose,
            passphrase,
        } => core::derive(
            &network,
            &read("Recovery phrase: ")?,
            &pass(passphrase)?,
            index,
            purpose.unwrap_or(core::purposes(&network)[0]),
        ),
        Cmd::Address { action } => match action {
            Address::Validate { network, address } => core::validate(&network, &address),
            Address::Verify {
                network,
                address,
                count,
                workers,
                passphrase,
            } => core::verify_with_workers(
                &network,
                &read("Recovery phrase: ")?,
                &pass(passphrase)?,
                &address,
                count,
                workers,
            ),
        },
        Cmd::Chains => Ok(core::row("networks", core::NETWORKS.join(", "))),
        Cmd::Standards => Ok(core::row(
            "standards",
            "BIP32/39/44/49/84/86, SLIP-0010 Ed25519, EIP-55, Web3 Secret Storage v3",
        )),
        Cmd::Doctor => core::doctor(),
        Cmd::Config { action } => {
            if let Some(a) = action {
                set(match a {
                    Config::Set { default_format } => default_format,
                    Config::Reset => Format::Table,
                })?
            }
            Ok(core::row("default format", preference()?.name()))
        }
        Cmd::Completions { shell } => {
            clap_complete::generate(shell, &mut Cli::command(), "recova", &mut io::stdout());
            Ok(core::Report::new())
        }
    }
}
fn app(c: Cli) -> Result<()> {
    let interactive = !c.non_interactive && io::stdin().is_terminal();
    if c.no_color || std::env::var_os("NO_COLOR").is_some() {
        ui::colors(false)
    }
    let format = match c.format {
        Some(f) => f,
        None => preference()?,
    };
    let mut cmd = c.command;
    let dashboard = cmd.is_none();
    loop {
        let op = match cmd.take() {
            Some(x) => x,
            None if interactive => match menu() {
                Ok(x) => x,
                Err(Error::Cancel) => return Ok(()),
                Err(e) => return Err(e),
            },
            None => {
                Cli::command().print_help().map_err(|_| Error::Io)?;
                return Ok(());
            }
        };
        let t = Instant::now();
        core::begin();
        match run(op, interactive).and_then(|r| {
            core::check()?;
            Ok(r)
        }) {
            Ok(mut r) if !r.is_empty() => {
                r.insert("elapsed_ms".into(), t.elapsed().as_millis().to_string());
                core::render(&mut io::stdout(), &r, format.name()).map_err(|_| Error::Io)?
            }
            Err(e) if dashboard => eprintln!("{e}"),
            Err(e) => return Err(e),
            _ => (),
        }
        if !dashboard {
            return Ok(());
        }
        eprintln!("Press Enter to return to RECOVA.");
        let mut line = String::new();
        io::stdin().read_line(&mut line).map_err(|_| Error::Io)?;
    }
}
fn main() -> ExitCode {
    let cli = match Cli::try_parse() {
        Ok(c) => c,
        Err(e) if e.use_stderr() => {
            eprintln!("Invalid command or argument. Run recova --help.");
            return ExitCode::from(2);
        }
        Err(e) => {
            let _ = e.print();
            return ExitCode::SUCCESS;
        }
    };
    if ctrlc::set_handler(core::cancel).is_err() {
        return ExitCode::from(6);
    }
    match app(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(e.code())
        }
    }
}
