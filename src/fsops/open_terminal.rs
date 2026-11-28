use super::*;

pub(crate) fn open_terminal(path: &Path) -> Result<(), String> {
    #[cfg(windows)]
    {
        let location = path.display().to_string().replace('\'', "''");
        let script = format!("Set-Location -LiteralPath '{}'", location);
        return std::process::Command::new("powershell.exe")
            .args(["-NoExit", "-Command", &script])
            .spawn()
            .map(|_| ())
            .map_err(|error| format!("Cannot open terminal: {}", error));
    }
    #[cfg(target_os = "macos")]
    {
        return std::process::Command::new("open")
            .args(["-a", "Terminal", &path.display().to_string()])
            .spawn()
            .map(|_| ())
            .map_err(|error| format!("Cannot open terminal: {}", error));
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let location = path.display().to_string();
        let candidates = [
            ("gnome-terminal", vec!["--working-directory", &location]),
            ("konsole", vec!["--new-tab", "--workdir", &location]),
            ("xfce4-terminal", vec!["--working-directory", &location]),
        ];
        for (program, args) in candidates {
            if std::process::Command::new(program)
                .args(args)
                .spawn()
                .is_ok()
            {
                return Ok(());
            }
        }
        return Err(String::from("No supported terminal was found"));
    }
}
