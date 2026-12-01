//! Desktop Entry spec 1.5: application entries and their `Exec` command lines.
//! https://specifications.freedesktop.org/desktop-entry/latest/

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use crate::platform::xdg;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DesktopEntry {
    /// The desktop file ID: the path under `applications/` with `/` turned into `-`.
    pub id: String,
    pub path: PathBuf,
    pub name: String,
    pub exec: String,
    pub try_exec: Option<String>,
    /// `Path`: the working directory of the program.
    pub working_directory: Option<String>,
    pub icon: Option<String>,
    pub mime_types: Vec<String>,
    pub terminal: bool,
    pub dbus_activatable: bool,
    /// `Hidden=true`: the entry is deleted, and still hides entries of the same ID in lower dirs.
    pub hidden: bool,
}

impl DesktopEntry {
    /// A file of this ID that is not a launchable application: it opens nothing, yet hides lower entries of its ID,
    /// since the first file with an ID wins (Desktop Entry spec, "Desktop File ID").
    pub fn shadow(id: String, path: PathBuf) -> Self {
        Self {
            id,
            path,
            hidden: true,
            ..Self::default()
        }
    }
}

impl DesktopEntry {
    /// The `[Desktop Entry]` of a `Type=Application` file; None for links, directories and entries that cannot launch.
    pub fn parse(id: String, path: PathBuf, contents: &str, languages: &[String]) -> Option<Self> {
        let groups = xdg::key_file(contents);
        let group = xdg::group(&groups, "Desktop Entry")?;
        if group.get("Type") != Some("Application") {
            return None;
        }
        let text = |key| {
            group
                .get(key)
                .map(xdg::unescape)
                .filter(|value| !value.is_empty())
        };
        let dbus_activatable = group.flag("DBusActivatable");
        let exec = text("Exec");
        if exec.is_none() && !dbus_activatable && !group.flag("Hidden") {
            return None;
        }
        Some(Self {
            name: group
                .localized("Name", languages)
                .map(xdg::unescape)
                .unwrap_or_else(|| id.clone()),
            exec: exec.unwrap_or_default(),
            try_exec: text("TryExec"),
            working_directory: text("Path"),
            icon: text("Icon"),
            mime_types: group
                .get("MimeType")
                .map(|value| xdg::list(value, ';'))
                .unwrap_or_default(),
            terminal: group.flag("Terminal"),
            dbus_activatable,
            hidden: group.flag("Hidden"),
            id,
            path,
        })
    }

    /// The argv of each process that opens `files`: one process for `%F`/`%U`, one per file for `%f`/`%u`,
    /// one without files when `Exec` takes none. Arguments go to the program as they are, never through a shell,
    /// and file names keep their bytes. Empty for an invalid `Exec` (an unknown field code, `%F`, `%U` or `%i`
    /// inside a longer argument), which the spec says not to run.
    pub fn command_lines(&self, files: &[PathBuf]) -> Vec<Vec<OsString>> {
        let Some(args) = split(&self.exec) else {
            return Vec::new();
        };
        let valid = args.iter().all(|arg| {
            field_codes(arg).all(|code| "fFuUickdDnNvm".contains(code))
                && (["%F", "%U", "%i"].contains(&arg.as_str())
                    || !field_codes(arg).any(|code| "FUi".contains(code)))
        });
        // A relative name could pass for an option (`-rf`); an absolute one cannot.
        let files: Vec<PathBuf> = files
            .iter()
            .map(|file| std::path::absolute(file).unwrap_or_else(|_| file.clone()))
            .collect();
        let codes = |codes: &str| {
            args.iter()
                .any(|arg| field_codes(arg).any(|code| codes.contains(code)))
        };
        let argvs = if !valid {
            Vec::new()
        } else if codes("fu") && !codes("FU") && files.len() > 1 {
            files
                .iter()
                .map(|file| self.expand(&args, std::slice::from_ref(file)))
                .collect()
        } else {
            vec![self.expand(&args, &files)]
        };
        argvs.into_iter().filter(|argv| !argv.is_empty()).collect()
    }

    fn expand(&self, args: &[String], files: &[PathBuf]) -> Vec<OsString> {
        let uri = |file: &PathBuf| OsString::from(bk::portal::file_uri(file));
        let mut argv = Vec::new();
        for arg in args {
            match arg.as_str() {
                "%F" => argv.extend(files.iter().map(|file| file.as_os_str().to_owned())),
                "%U" => argv.extend(files.iter().map(uri)),
                "%i" => argv.extend(
                    self.icon
                        .iter()
                        .flat_map(|icon| ["--icon", icon.as_str()])
                        .map(OsString::from),
                ),
                _ => {
                    let mut text = OsString::new();
                    let mut chars = arg.chars();
                    while let Some(char) = chars.next() {
                        if char != '%' {
                            text.push(char.encode_utf8(&mut [0; 4]));
                            continue;
                        }
                        match chars.next() {
                            Some('f') => text.extend(files.first().map(|file| file.as_os_str())),
                            Some('u') => text.extend(files.first().map(uri)),
                            Some('c') => text.push(&self.name),
                            Some('k') => text.push(&self.path),
                            Some('%') => text.push("%"),
                            // Deprecated codes (%d %D %n %N %v %m) are removed.
                            _ => {}
                        }
                    }
                    // An argument made only of field codes that expand to nothing is dropped, not passed empty.
                    if !text.is_empty() || field_codes(arg).count() * 2 != arg.chars().count() {
                        argv.push(text);
                    }
                }
            }
        }
        argv
    }

    /// The program `Exec` runs, for the spec's "is it installed" check.
    pub fn program(&self) -> Option<String> {
        split(&self.exec)?.into_iter().next()
    }
}

/// The field codes in an argument, `%%` excluded.
fn field_codes(arg: &str) -> impl Iterator<Item = char> + '_ {
    let mut chars = arg.chars();
    std::iter::from_fn(move || {
        while let Some(char) = chars.next() {
            if char == '%' {
                match chars.next() {
                    Some('%') | None => {}
                    Some(code) => return Some(code),
                }
            }
        }
        None
    })
}

/// Splits an unescaped `Exec` on spaces, keeping double-quoted parts with their `\"`, `` \` ``, `\$`, `\\` escapes.
/// None for an unclosed quote.
pub fn split(exec: &str) -> Option<Vec<String>> {
    let mut args = Vec::new();
    let mut chars = exec.chars().peekable();
    loop {
        while chars
            .next_if(|char| *char == ' ' || *char == '\t')
            .is_some()
        {}
        if chars.peek().is_none() {
            return Some(args);
        }
        let mut arg = String::new();
        while let Some(char) = chars.next_if(|char| *char != ' ' && *char != '\t') {
            if char != '"' {
                arg.push(char);
                continue;
            }
            loop {
                match chars.next()? {
                    '"' => break,
                    '\\' => match chars.next()? {
                        escaped @ ('"' | '`' | '$' | '\\') => arg.push(escaped),
                        other => arg.extend(['\\', other]),
                    },
                    other => arg.push(other),
                }
            }
        }
        args.push(arg);
    }
}

/// The desktop file ID of `file` under the `applications` dir: `kde/foo.desktop` is `kde-foo.desktop`.
pub fn id(applications: &Path, file: &Path) -> Option<String> {
    let relative = file.strip_prefix(applications).ok()?;
    let parts: Vec<_> = relative.iter().map(|part| part.to_string_lossy()).collect();
    Some(parts.join("-"))
}

/// A KDE service menu (`Type=Service` with `MimeType` and `Actions`, which Dolphin reads from `kio/servicemenus`):
/// its MIME patterns and one launchable entry per `[Desktop Action x]`, its id `file#x`.
pub fn service_menu(
    id: &str,
    path: PathBuf,
    contents: &str,
    languages: &[String],
) -> Option<(Vec<String>, Vec<DesktopEntry>)> {
    let groups = xdg::key_file(contents);
    let group = xdg::group(&groups, "Desktop Entry")?;
    if group.get("Type") != Some("Service") || group.flag("Hidden") {
        return None;
    }
    let mimes = xdg::list(group.get("MimeType")?, ';');
    let actions = xdg::list(group.get("Actions")?, ';')
        .into_iter()
        .filter_map(|action| {
            let found = xdg::group(&groups, &format!("Desktop Action {action}"))?;
            Some(DesktopEntry {
                id: format!("{id}#{action}"),
                path: path.clone(),
                name: found.localized("Name", languages).map(xdg::unescape)?,
                exec: found.get("Exec").map(xdg::unescape)?,
                icon: found.get("Icon").map(xdg::unescape),
                ..DesktopEntry::default()
            })
        })
        .collect();
    Some((mimes, actions))
}

/// Whether a service menu's `MimeType` patterns take `mime`: the type itself, `group/*`, `all/all`, or `all/allfiles`
/// for anything but a folder.
pub fn mime_matches(patterns: &[String], mime: &str) -> bool {
    patterns.iter().any(|pattern| match pattern.as_str() {
        "all/all" => true,
        "all/allfiles" => mime != "inode/directory",
        _ => {
            pattern == mime
                || pattern
                    .strip_suffix("/*")
                    .is_some_and(|group| mime.split('/').next() == Some(group))
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_service_menu_gives_one_entry_per_action_and_matches_its_types() {
        let file = "[Desktop Entry]\nType=Service\nMimeType=image/*;application/pdf;\nActions=rotate;shrink\n\n\
                    [Desktop Action rotate]\nName=Rotate\nName[es]=Girar\nIcon=object-rotate-right\n\
                    Exec=convert -rotate 90 %f %f\n\n[Desktop Action shrink]\nName=Shrink\nExec=shrink %F\n";
        let (mimes, actions) = service_menu(
            "tools.desktop",
            PathBuf::from("/s/tools.desktop"),
            file,
            &["es".into()],
        )
        .unwrap();
        assert_eq!(actions.len(), 2);
        assert_eq!(
            (actions[0].id.as_str(), actions[0].name.as_str()),
            ("tools.desktop#rotate", "Girar")
        );
        assert_eq!(
            actions[1].command_lines(&[PathBuf::from("/a.png")]).len(),
            1
        );
        assert!(mime_matches(&mimes, "image/png"));
        assert!(mime_matches(&mimes, "application/pdf"));
        assert!(!mime_matches(&mimes, "text/plain"));
        assert!(mime_matches(&["all/allfiles".into()], "text/plain"));
        assert!(!mime_matches(&["all/allfiles".into()], "inode/directory"));
        let app = "[Desktop Entry]\nType=Application\nMimeType=image/*;\nActions=a\n";
        assert_eq!(service_menu("app.desktop", PathBuf::new(), app, &[]), None);
    }

    fn entry(exec: &str) -> DesktopEntry {
        let file = format!(
            "[Desktop Entry]\nType=Application\nName=Editor\nName[es]=Editor de texto\nIcon=accessories-text-editor\nMimeType=text/plain;text/x-csrc;\nExec={exec}\n[Desktop Action new]\nExec=other\n"
        );
        DesktopEntry::parse(
            "editor.desktop".into(),
            "/usr/share/applications/editor.desktop".into(),
            &file,
            &["es".into()],
        )
        .unwrap()
    }

    #[test]
    fn parse_reads_application_keys_and_skips_links_and_entries_without_exec() {
        let editor = entry("editor %F");
        assert_eq!(editor.name, "Editor de texto");
        assert_eq!(editor.mime_types, ["text/plain", "text/x-csrc"]);
        assert_eq!(editor.icon.as_deref(), Some("accessories-text-editor"));
        let parse = |text: &str| DesktopEntry::parse("x.desktop".into(), "x".into(), text, &[]);
        assert!(parse("[Desktop Entry]\nType=Link\nURL=https://example.org\n").is_none());
        assert!(parse("[Desktop Entry]\nType=Application\nName=X\n").is_none());
        assert!(
            parse("[Desktop Entry]\nType=Application\nName=X\nDBusActivatable=true\n").is_some()
        );
        assert!(
            parse("[Desktop Entry]\nType=Application\nHidden=true\n")
                .is_some_and(|entry| entry.hidden)
        );
    }

    #[test]
    fn split_undoes_quoting_and_keeps_reserved_characters_literal() {
        let exec =
            xdg::unescape(r#"sh -c "echo \\"hi\\" \\$HOME \\\\ \\`x\\`" --name="a b" "" end"#);
        assert_eq!(
            split(&exec).unwrap(),
            [
                "sh",
                "-c",
                r#"echo "hi" $HOME \ `x`"#,
                "--name=a b",
                "",
                "end"
            ]
        );
        assert_eq!(split("a \"open"), None);
    }

    #[test]
    fn command_lines_expand_field_codes_without_reexpanding_file_names() {
        use std::os::unix::ffi::OsStringExt;
        let files = [PathBuf::from("/tmp/a %u b.txt"), PathBuf::from("/tmp/c;d")];
        assert_eq!(
            entry("editor %F").command_lines(&files),
            [["editor", "/tmp/a %u b.txt", "/tmp/c;d"]]
        );
        assert_eq!(
            entry("editor --file=%f").command_lines(&files),
            [
                ["editor", "--file=/tmp/a %u b.txt"],
                ["editor", "--file=/tmp/c;d"]
            ]
        );
        assert_eq!(
            entry("editor %U").command_lines(&files[..1]),
            [["editor", "file:///tmp/a%20%25u%20b.txt"]]
        );
        assert_eq!(
            entry("editor %i %c %k 100%% %d %u").command_lines(&[]),
            [[
                "editor",
                "--icon",
                "accessories-text-editor",
                "Editor de texto",
                "/usr/share/applications/editor.desktop",
                "100%"
            ]]
        );
        assert_eq!(entry("editor").command_lines(&files), [["editor"]]);
        assert_eq!(
            entry("\"/opt/my app/run\" %f").program().as_deref(),
            Some("/opt/my app/run")
        );
        let latin1 = PathBuf::from(OsString::from_vec(b"/t/caf\xe9.txt".to_vec()));
        assert_eq!(
            entry("editor %f").command_lines(std::slice::from_ref(&latin1)),
            [vec![OsString::from("editor"), latin1.into_os_string()]]
        );
    }

    #[test]
    fn command_lines_refuse_invalid_exec_and_never_return_an_empty_argv() {
        let files = [PathBuf::from("/a"), PathBuf::from("/b")];
        assert!(entry("app %x %F").command_lines(&files).is_empty());
        assert!(entry("app --files=%F").command_lines(&files).is_empty());
        assert!(entry("%f").command_lines(&[]).is_empty());
        let relative = entry("rm %f").command_lines(&[PathBuf::from("-rf")]);
        assert!(relative[0][1].to_string_lossy().ends_with("/-rf") && relative[0][1] != "-rf");
    }

    #[test]
    fn id_turns_subdirectories_into_dashes() {
        let id = id(
            Path::new("/usr/share/applications"),
            Path::new("/usr/share/applications/kde/foo.desktop"),
        );
        assert_eq!(id.as_deref(), Some("kde-foo.desktop"));
    }
}
