//! The start menu entry carries the name the user gave the program.
//!
//! The packaged entry in `/usr` stays untouched: a copy below the user's data
//! directory overrides it, and resetting the name removes that copy again so
//! package updates are not shadowed.

use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use tm_core::{Result, TmError};

const ENTRY_FILE_NAME: &str = "io.github.aufkrawall.Taskman.desktop";
/// Says how the user's entry came to carry our name: `copy` of the system's
/// entry, or an `edited` one that was there before.
const MARKER: &str = "X-TaskDeck-Launcher=";

fn data_home() -> Option<PathBuf> {
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| {
            std::env::var_os("HOME")
                .map(PathBuf::from)
                .filter(|path| path.is_absolute())
                .map(|home| home.join(".local/share"))
        })
}

fn system_dirs() -> Vec<PathBuf> {
    let listed = std::env::var_os("XDG_DATA_DIRS").unwrap_or_default();
    let mut dirs: Vec<PathBuf> = std::env::split_paths(&listed)
        .filter(|path| path.is_absolute())
        .collect();
    if dirs.is_empty() {
        dirs = vec!["/usr/local/share".into(), "/usr/share".into()];
    }
    dirs
}

pub(super) fn set_name(name: &str) -> Result<()> {
    let Some(home) = data_home() else {
        return Ok(());
    };
    if apply(&home, &system_dirs(), name)? {
        refresh_menu_cache();
    }
    Ok(())
}

/// KDE's start menu reads a cache; without this the old name can linger.
fn refresh_menu_cache() {
    let Ok(tool) = super::services::trusted_system_tool("kbuildsycoca6") else {
        return;
    };
    std::thread::spawn(move || {
        if let Err(error) = std::process::Command::new(tool).output() {
            tracing::warn!(%error, "could not refresh the start menu cache");
        }
    });
}

fn read_entry(path: &Path) -> Result<Option<String>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(TmError::Platform {
            context: "start menu entry",
            detail: format!("cannot read {}: {error}", path.display()),
        }),
    }
}

/// `entry` with every `Name` of its `[Desktop Entry]` group set to `name`, or
/// `None` when it has none.
fn renamed(entry: &str, name: &str, marker: Option<&str>) -> Option<String> {
    let value = name.replace('\\', "\\\\");
    let mut in_entry = false;
    let mut found = false;
    let mut out = String::new();
    for line in entry.lines() {
        if line.starts_with('[') {
            in_entry = line.trim() == "[Desktop Entry]";
        }
        if in_entry && line.starts_with(MARKER) {
            continue;
        }
        let key = line.split_once('=').map(|(key, _)| key.trim_end());
        let is_name = in_entry
            && key.is_some_and(|key| {
                key == "Name" || (key.starts_with("Name[") && key.ends_with(']'))
            });
        match key.filter(|_| is_name) {
            Some(key) => {
                out.push_str(key);
                out.push('=');
                out.push_str(&value);
                out.push('\n');
                if key == "Name" {
                    found = true;
                    if let Some(marker) = marker {
                        out.push_str(MARKER);
                        out.push_str(marker);
                        out.push('\n');
                    }
                }
            }
            None => {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    found.then_some(out)
}

fn marker_of(entry: &str) -> Option<&str> {
    entry.lines().find_map(|line| line.strip_prefix(MARKER))
}

fn write_entry(path: &Path, text: &str) -> Result<()> {
    let fail = |error: std::io::Error| TmError::Platform {
        context: "start menu entry",
        detail: format!("cannot write {}: {error}", path.display()),
    };
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(fail)?;
    }
    let temp = path.with_extension(format!("desktop.tmp-{}", std::process::id()));
    let mut file = fs::File::create(&temp).map_err(fail)?;
    file.write_all(text.as_bytes()).map_err(fail)?;
    drop(file);
    fs::rename(&temp, path).map_err(fail)
}

fn remove_entry(path: &Path) -> Result<bool> {
    match fs::remove_file(path) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(TmError::Platform {
            context: "start menu entry",
            detail: format!("cannot remove {}: {error}", path.display()),
        }),
    }
}

/// Bring the user's entry in line with `name`. True when a file changed.
fn apply(data_home: &Path, system_dirs: &[PathBuf], name: &str) -> Result<bool> {
    let path = data_home.join("applications").join(ENTRY_FILE_NAME);
    let existing = read_entry(&path)?;
    let marker = existing.as_deref().and_then(marker_of);
    let name = tm_core::app_name::sanitize(name);

    if name.is_empty() {
        return match (marker, &existing) {
            (Some("copy"), _) => remove_entry(&path),
            (Some(_), Some(entry)) => match renamed(entry, tm_core::APP_NAME, None) {
                Some(text) => write_entry(&path, &text).map(|()| true),
                None => Ok(false),
            },
            _ => Ok(false),
        };
    }

    // A copy is made anew from the installed entry, so updates to it arrive.
    let new = if existing.is_none() || marker == Some("copy") {
        let mut system = None;
        for dir in system_dirs.iter().filter(|dir| dir.as_path() != data_home) {
            system = read_entry(&dir.join("applications").join(ENTRY_FILE_NAME))?;
            if system.is_some() {
                break;
            }
        }
        match system {
            Some(entry) => renamed(&entry, &name, Some("copy")),
            // The program is gone from the system: so is the reason for a copy.
            None => return remove_entry(&path),
        }
    } else {
        existing
            .as_deref()
            .filter(|entry| {
                entry
                    .lines()
                    // An entry written before the rename still says `taskman`.
                    .any(|line| {
                        line.starts_with("Exec=")
                            && (line.contains("taskdeck") || line.contains("taskman"))
                    })
            })
            .and_then(|entry| renamed(entry, &name, Some("edited")))
    };
    match new {
        Some(text) if existing.as_deref() != Some(text.as_str()) => {
            write_entry(&path, &text).map(|()| true)
        }
        _ => Ok(false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PACKAGED: &str = "[Desktop Entry]\nType=Application\nName=TaskDeck\n\
                            Name[de]=TaskDeck\nGenericName=Task Manager\nExec=taskman\n";

    fn scratch(tag: &str) -> (PathBuf, PathBuf) {
        let root = std::env::temp_dir().join(format!("tm-launcher-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let (home, system) = (root.join("home"), root.join("system"));
        fs::create_dir_all(system.join("applications")).unwrap();
        fs::create_dir_all(home.join("applications")).unwrap();
        (home, system)
    }

    fn entry(dir: &Path) -> PathBuf {
        dir.join("applications").join(ENTRY_FILE_NAME)
    }

    #[test]
    fn a_new_name_overrides_the_packaged_entry_and_a_reset_removes_the_override() {
        let (home, system) = scratch("copy");
        let dirs = vec![system.clone()];
        fs::write(entry(&system), PACKAGED).unwrap();

        assert!(apply(&home, &dirs, "Cyber\\Deck").unwrap());
        let text = fs::read_to_string(entry(&home)).unwrap();
        assert!(text.contains("\nName=Cyber\\\\Deck\n"), "{text}");
        assert!(text.contains("\nName[de]=Cyber\\\\Deck\n"), "{text}");
        assert!(text.contains("GenericName=Task Manager"));
        assert!(text.contains("X-TaskDeck-Launcher=copy"));
        assert!(!apply(&home, &dirs, "Cyber\\Deck").unwrap(), "unchanged");
        assert_eq!(fs::read_to_string(entry(&system)).unwrap(), PACKAGED);

        assert!(apply(&home, &dirs, "").unwrap());
        assert!(!entry(&home).exists());
    }

    #[test]
    fn an_entry_of_the_users_own_is_edited_and_given_back() {
        let (home, system) = scratch("edited");
        let own = PACKAGED.replace("Exec=taskman", "Exec=/opt/taskman/taskman");
        fs::write(entry(&home), &own).unwrap();

        assert!(apply(&home, std::slice::from_ref(&system), "Board").unwrap());
        assert!(
            fs::read_to_string(entry(&home))
                .unwrap()
                .contains("Name=Board")
        );
        assert!(apply(&home, &[system], "").unwrap());
        assert_eq!(fs::read_to_string(entry(&home)).unwrap(), own);
    }

    #[test]
    fn another_programs_entry_and_a_missing_install_are_left_alone() {
        let (home, system) = scratch("foreign");
        let dirs = vec![system];
        assert!(!apply(&home, &dirs, "Board").unwrap());
        assert!(!entry(&home).exists());

        let foreign = PACKAGED.replace("Exec=taskman", "Exec=other");
        fs::write(entry(&home), &foreign).unwrap();
        assert!(!apply(&home, &dirs, "Board").unwrap());
        assert_eq!(fs::read_to_string(entry(&home)).unwrap(), foreign);
    }
}
