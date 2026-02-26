fn escape_argument(argument: &str) -> String {
    let is_safe = argument
        .chars()
        .all(|character| character.is_alphanumeric() || "-_./".contains(character));

    if is_safe {
        argument.to_string()
    } else {
        format!("'{}'", argument.replace('\'', "'\\''"))
    }
}

#[must_use]
pub fn wrap_in_shell(command_line: &str, fallback_shell: &str) -> (String, Vec<String>) {
    let escaped_fallback = escape_argument(fallback_shell);

    #[cfg(unix)]
    {
        let shell_script = format!("{command_line}; exec {escaped_fallback}");
        ("bash".to_string(), vec!["-c".to_string(), shell_script])
    }

    #[cfg(windows)]
    {
        let shell_script = format!("{command_line} & {escaped_fallback}");
        ("cmd.exe".to_string(), vec!["/C".to_string(), shell_script])
    }
}
