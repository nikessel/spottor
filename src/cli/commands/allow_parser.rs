//! `allow-parser EXT`: allow the custom parser the configuration names for a file extension, for
//! this repository, as its program files are now; `--revoke` withdraws it.

use super::super::env::Run;
use super::super::{CliError, Env};
use crate::anchor::AnchorError;
use crate::cli::output::stdoutln;
use crate::parse::{Parser, ParserMap, trust};

/// Arguments of `allow-parser`.
#[derive(Debug, clap::Args)]
pub struct AllowParserArgs {
    /// The file extension, as in `[parsers]` (`py`).
    pub ext: String,
    /// Withdraw the allowance instead.
    #[arg(long)]
    pub revoke: bool,
}

/// Run `allow-parser`.
///
/// # Errors
///
/// Fails outside a repository or when the configuration does not read; with `CliError::Usage`
/// when the configuration names no custom parser for the extension, and with `CliError::Anchor`
/// when the list of allowed parsers or the parser's program files cannot be read or written.
pub fn run(env: &Env, args: AllowParserArgs) -> Result<u8, CliError> {
    let repo = env.repo()?;
    let write = env.run == Run::Write;
    let dry = if write { "" } else { "(dry run) " };
    if args.revoke {
        let removed = trust::revoke(&repo, &args.ext, write).map_err(AnchorError::from)?;
        if removed {
            stdoutln!(
                "{dry}the parser for .{} files is no longer allowed here",
                args.ext
            )?;
        } else {
            stdoutln!("{dry}no parser for .{} files was allowed here", args.ext)?;
        }
        return Ok(0);
    }
    let config = env.config(&repo, &env.cwd)?;
    let map = ParserMap::from_config(&config)?;
    let Parser::Custom(spec) = map.for_ext(&args.ext) else {
        return Err(CliError::usage(NoCustomParser(args.ext.clone())));
    };
    trust::allow(&repo, spec, write).map_err(AnchorError::from)?;
    stdoutln!(
        "{dry}allowed `{}` to parse .{} files in {} (until its program files change)",
        spec.command.join(" "),
        args.ext,
        repo.root.display()
    )?;
    Ok(0)
}

/// The configuration names no custom parser for files of this extension.
#[derive(Debug, thiserror::Error)]
#[error("the configuration names no custom parser for .{0} files")]
pub(crate) struct NoCustomParser(String);
