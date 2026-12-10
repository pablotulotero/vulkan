//! Builds the command behind the tab bar's AWS SSO button.

use std::path::PathBuf;

/// Logs in once for every profile that shares the configured SSO session.
const LOGIN_COMMAND: &str = "aws sso login";

fn config_path() -> Option<PathBuf> {
    std::env::var_os("AWS_CONFIG_FILE")
        .map(PathBuf::from)
        .or_else(|| dirs::home_dir().map(|home| home.join(".aws").join("config")))
}

/// Names of the `[sso-session NAME]` sections that are safe to pass on a shell command line.
fn sso_session_names(config: &str) -> Vec<&str> {
    config
        .lines()
        .filter_map(|line| line.trim().strip_prefix("[sso-session")?.strip_suffix(']'))
        .map(str::trim)
        .filter(|name| {
            !name.is_empty()
                && name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        })
        .collect()
}

fn command_for_config(config: &str) -> String {
    match sso_session_names(config).as_slice() {
        [session] => format!("{LOGIN_COMMAND} --sso-session {session}"),
        _ => LOGIN_COMMAND.to_owned(),
    }
}

/// The login command for the user's AWS configuration: with `--sso-session` when exactly one SSO
/// session is defined, so a single login covers all of its profiles.
pub fn login_command() -> String {
    let config = config_path().and_then(|path| std::fs::read_to_string(path).ok());
    command_for_config(config.as_deref().unwrap_or_default())
}

#[cfg(test)]
#[path = "aws_sso_tests.rs"]
mod tests;
