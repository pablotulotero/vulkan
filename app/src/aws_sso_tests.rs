use super::*;

#[test]
fn uses_the_only_sso_session() {
    let config = "[profile a]\nsso_session = team\n\n[sso-session team]\nsso_start_url = https://x\n";
    assert_eq!(command_for_config(config), "aws sso login --sso-session team");
}

#[test]
fn falls_back_to_plain_login_without_or_with_several_sessions() {
    assert_eq!(command_for_config(""), "aws sso login");
    let several = "[sso-session one]\n[sso-session two]\n";
    assert_eq!(command_for_config(several), "aws sso login");
}

#[test]
fn ignores_session_names_that_are_unsafe_in_a_shell() {
    let config = "[sso-session evil; rm -rf ~]\n";
    assert_eq!(command_for_config(config), "aws sso login");
}
