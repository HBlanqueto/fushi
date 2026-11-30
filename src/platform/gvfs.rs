use super::Ask;

/// What `gio mount` waits for at the end of `output`, in the C locale (GLib's `gio-tool-mount.c`, linux-integration.md §11):
/// a field (`User [ana]: `, `Domain: `, `Password: `) or a numbered choice ending in `Choice: `. None while it writes.
pub fn waiting_for(output: &str) -> Option<Ask> {
    let text = output.strip_suffix(": ")?;
    let (before, last) = text.rsplit_once('\n').unwrap_or(("", text));
    let lines: Vec<&str> = before
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect();
    if last == "Choice" {
        let choices: Vec<String> = lines
            .iter()
            .filter_map(|line| line.strip_prefix('[')?.split_once("] "))
            .map(|(_, choice)| choice.to_owned())
            .collect();
        let message = lines
            .iter()
            .filter(|line| !line.starts_with('['))
            .copied()
            .collect::<Vec<_>>()
            .join("\n");
        return (!choices.is_empty()).then_some(Ask::Choice { message, choices });
    }
    let (label, default) = match last
        .strip_suffix(']')
        .and_then(|rest| rest.split_once(" ["))
    {
        Some((label, default)) => (label, Some(default.to_owned())),
        None => (last, None),
    };
    ["User", "Domain", "Password"]
        .contains(&label)
        .then(|| Ask::Field {
            label: label.to_owned(),
            default,
        })
}

/// The folder of the GVfs FUSE dir a mount added: the one in `after` that `before` lacks, else the one whose
/// mount spec names `uri`'s host (`sftp:host=example.org,user=ana`, `smb-share:server=nas,share=docs`).
pub fn share_for(uri: &str, before: &[String], after: &[String]) -> Option<String> {
    if let Some(added) = after.iter().find(|name| !before.contains(name)) {
        return Some(added.clone());
    }
    let authority = uri.split_once("://")?.1.split('/').next()?;
    let host = authority.rsplit('@').next()?.split(':').next()?;
    after
        .iter()
        .find(|name| {
            name.split_once(':').is_some_and(|(_, spec)| {
                spec.split(',')
                    .any(|key| key == format!("host={host}") || key == format!("server={host}"))
            })
        })
        .cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gio_mount_waits_for_a_field_or_a_choice() {
        let asked = "Authentication Required\nEnter user and password for share “docs” on “nas”:\nUser [ana]: ";
        assert_eq!(
            waiting_for(asked),
            Some(Ask::Field {
                label: "User".into(),
                default: Some("ana".into())
            })
        );
        assert_eq!(
            waiting_for("Password: "),
            Some(Ask::Field {
                label: "Password".into(),
                default: None
            })
        );
        let question = "Can’t verify the identity of “nas”.\nThe fingerprint is 9c:…\n[1] Log In Anyway\n[2] Cancel\nChoice: ";
        assert_eq!(
            waiting_for(question),
            Some(Ask::Choice {
                message: "Can’t verify the identity of “nas”.\nThe fingerprint is 9c:…".into(),
                choices: vec!["Log In Anyway".into(), "Cancel".into()]
            })
        );
        assert_eq!(waiting_for("Authentication Required\n"), None);
        assert_eq!(waiting_for("Error: no such host: "), None);
    }

    #[test]
    fn the_share_is_the_new_folder_else_the_one_naming_the_host() {
        let before = vec!["ftp:host=old.example".to_owned()];
        let after = vec![
            "ftp:host=old.example".to_owned(),
            "sftp:host=nas,port=2222,user=ana".to_owned(),
        ];
        assert_eq!(
            share_for("sftp://ana@nas:2222/home", &before, &after).as_deref(),
            Some("sftp:host=nas,port=2222,user=ana")
        );
        let mounted = vec!["smb-share:server=nas,share=docs".to_owned()];
        assert_eq!(
            share_for("smb://nas/docs", &mounted, &mounted).as_deref(),
            Some("smb-share:server=nas,share=docs")
        );
        assert_eq!(share_for("smb://other/docs", &mounted, &mounted), None);
    }
}
