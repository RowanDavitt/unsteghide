use std::{
    env,
    path::{Path, PathBuf},
    vec,
};

use clap::{Arg, ArgGroup, command, value_parser};

struct Config {
    steg_file: PathBuf,
    hashfiles: Vec<PathBuf>,
    passwordfiles: Vec<PathBuf>,
}

impl Config {
    fn build() -> Config {
        let matches = command!()
            .arg_required_else_help(true)
            .arg(
                Arg::new("md5hashfile")
                    .short('m')
                    .long("md5")
                    .value_parser(value_parser!(PathBuf))
                    .help("File containing one MD5 hash per line")
                    .action(clap::ArgAction::Append),
            )
            .arg(
                Arg::new("passwordfile")
                    .short('p')
                    .long("pass")
                    .value_parser(value_parser!(PathBuf))
                    .help("File containing one MD5 hash per line")
                    .action(clap::ArgAction::Append),
            )
            .group(
                ArgGroup::new("guessfiles")
                    .required(true)
                    .args(["md5hashfile", "passwordfile"]),
            )
            .arg(
                Arg::new("stegfile")
                    .value_parser(value_parser!(PathBuf))
                    .required(true),
            )
            .get_matches();

        let steg_file: PathBuf = matches
            .get_one::<PathBuf>("stegfile")
            .expect("Stegfile is required")
            .clone();

        let hashfiles: Vec<PathBuf> =
            if let Some(maybe_hashfiles) = matches.get_many::<PathBuf>("md5hashfile") {
                maybe_hashfiles.cloned().collect()
            } else {
                vec![]
            };

        let passwordfiles: Vec<PathBuf> =
            if let Some(maybe_passwordfiles) = matches.get_many::<PathBuf>("passwordfile") {
                maybe_passwordfiles.cloned().collect()
            } else {
                vec![]
            };

        Config {
            steg_file,
            hashfiles,
            passwordfiles,
        }
    }
}

fn main() {
    let conf = Config::build();
}
