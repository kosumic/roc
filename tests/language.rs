use std::process::Command;

fn story(locales: &[(&str, &str)], flags: &[&str]) -> String {
    let mut command = Command::new(env!("CARGO_BIN_EXE_roc"));
    for key in ["LC_ALL", "LC_MESSAGES", "LANGUAGE", "LANG"] {
        command.env_remove(key);
    }
    let output = command
        .envs(locales.iter().copied())
        .args(flags)
        .args(["story", "孙文"])
        .output()
        .unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn terminal_language_follows_the_system_unless_overridden() {
    let locales = [
        ("LANG", "en_US.UTF-8"),
        ("LC_MESSAGES", "ja_JP.UTF-8"),
        ("LC_ALL", "zh_CN.UTF-8"),
    ];
    assert!(story(&locales[..1], &[]).starts_with("Sun Yat-sen"));
    assert!(story(&locales[..2], &[]).starts_with("孫文"));
    assert!(story(&locales, &[]).starts_with("《孙文》"));
    assert!(story(&locales, &["--lang", "en"]).starts_with("Sun Yat-sen"));
    assert!(story(&[("LANGUAGE", "fr:ja:en")], &[]).starts_with("孫文"));
    assert!(story(&[("LANG", "fr_FR.UTF-8")], &[]).starts_with("《孙文》"));
}
