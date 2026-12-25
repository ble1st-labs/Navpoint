use bevy::prelude::*;
use std::{
    fs::{self, OpenOptions},
    io::{self, Write as _},
    path::{Path, PathBuf},
};

pub(crate) const MIN_UI_SCALE: f32 = 0.75;
pub(crate) const MAX_UI_SCALE: f32 = 1.25;
const DEFAULT_UI_SCALE: f32 = 1.0;
const FORMAT_VERSION: u32 = 1;
const SETTINGS_FILENAME: &str = "settings.cfg";

#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub(crate) struct UserSettings {
    pub(crate) ui_scale: f32,
    pub(crate) show_fps: bool,
}

impl Default for UserSettings {
    fn default() -> Self {
        Self {
            ui_scale: DEFAULT_UI_SCALE,
            show_fps: false,
        }
    }
}

impl UserSettings {
    fn sanitized(self) -> Self {
        Self {
            ui_scale: if self.ui_scale.is_finite() {
                self.ui_scale.clamp(MIN_UI_SCALE, MAX_UI_SCALE)
            } else {
                DEFAULT_UI_SCALE
            },
            show_fps: self.show_fps,
        }
    }
}

pub(crate) fn load() -> io::Result<UserSettings> {
    load_from(&default_path()?)
}

pub(crate) fn save(settings: &UserSettings) -> io::Result<PathBuf> {
    let path = default_path()?;
    save_to(&path, settings)?;
    Ok(path)
}

fn load_from(path: &Path) -> io::Result<UserSettings> {
    match fs::read_to_string(path) {
        Ok(contents) => parse(&contents),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(UserSettings::default()),
        Err(error) => Err(error),
    }
}

fn parse(contents: &str) -> io::Result<UserSettings> {
    let mut settings = UserSettings::default();
    let mut version_seen = false;
    let mut scale_seen = false;
    let mut fps_seen = false;

    for (index, line) in contents.lines().enumerate() {
        if line.is_empty() {
            continue;
        }
        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| invalid_data(format!("invalid settings line {}", index + 1)))?;
        match key {
            "version" => {
                let version = value.parse::<u32>().map_err(|_| {
                    invalid_data(format!("invalid settings version on line {}", index + 1))
                })?;
                if version != FORMAT_VERSION {
                    return Err(invalid_data(format!(
                        "unsupported settings version {version}"
                    )));
                }
                version_seen = true;
            }
            "ui_scale" => {
                settings.ui_scale = value
                    .parse::<f32>()
                    .map_err(|_| invalid_data(format!("invalid UI scale on line {}", index + 1)))?;
                scale_seen = true;
            }
            "show_fps" => {
                settings.show_fps = match value {
                    "true" => true,
                    "false" => false,
                    _ => {
                        return Err(invalid_data(format!(
                            "invalid FPS setting on line {}",
                            index + 1
                        )));
                    }
                };
                fps_seen = true;
            }
            _ => {
                return Err(invalid_data(format!(
                    "unknown settings key on line {}",
                    index + 1
                )));
            }
        }
    }

    if !version_seen || !scale_seen || !fps_seen {
        return Err(invalid_data("incomplete settings file"));
    }
    Ok(settings.sanitized())
}

fn save_to(path: &Path, settings: &UserSettings) -> io::Result<()> {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent)?;
    }
    let settings = settings.sanitized();
    let contents = format!(
        "version={FORMAT_VERSION}\nui_scale={:.2}\nshow_fps={}\n",
        settings.ui_scale, settings.show_fps
    );
    let mut temporary = path.as_os_str().to_os_string();
    temporary.push(".tmp");
    let temporary = PathBuf::from(temporary);

    let result = (|| {
        let mut file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&temporary)?;
        file.write_all(contents.as_bytes())?;
        file.sync_all()?;
        drop(file);
        #[cfg(target_os = "windows")]
        if path.exists() {
            fs::remove_file(path)?;
        }
        fs::rename(&temporary, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

fn invalid_data(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

fn default_path() -> io::Result<PathBuf> {
    if let Some(path) = std::env::var_os("NAVPOINT_SETTINGS_PATH") {
        return Ok(PathBuf::from(path));
    }
    platform_path()
}

#[cfg(target_os = "android")]
fn platform_path() -> io::Result<PathBuf> {
    let app = bevy::android::ANDROID_APP.get().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            "Android application is not initialized",
        )
    })?;
    app.internal_data_path()
        .or_else(|| app.external_data_path())
        .map(|path| path.join(SETTINGS_FILENAME))
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "Android application data directory is unavailable",
            )
        })
}

#[cfg(all(not(target_os = "android"), target_os = "windows"))]
fn platform_path() -> io::Result<PathBuf> {
    Ok(std::env::var_os("APPDATA")
        .or_else(|| std::env::var_os("LOCALAPPDATA"))
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("Navpoint")
        .join(SETTINGS_FILENAME))
}

#[cfg(all(not(target_os = "android"), not(target_os = "windows")))]
fn platform_path() -> io::Result<PathBuf> {
    if let Some(directory) = std::env::var_os("XDG_CONFIG_HOME") {
        return Ok(PathBuf::from(directory)
            .join("navpoint")
            .join(SETTINGS_FILENAME));
    }
    if let Some(home) = std::env::var_os("HOME") {
        return Ok(PathBuf::from(home)
            .join(".config")
            .join("navpoint")
            .join(SETTINGS_FILENAME));
    }
    Ok(std::env::temp_dir()
        .join("navpoint")
        .join(SETTINGS_FILENAME))
}

#[cfg(test)]
mod tests {
    use super::{MAX_UI_SCALE, UserSettings, load_from, save_to};
    use std::path::PathBuf;

    fn test_directory() -> PathBuf {
        std::env::temp_dir().join(format!(
            "navpoint-settings-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ))
    }

    #[test]
    fn missing_file_returns_defaults() {
        let directory = test_directory();
        let settings = load_from(&directory.join("settings.cfg"))
            .expect("missing settings should use defaults");
        assert_eq!(settings, UserSettings::default());
    }

    #[test]
    fn roundtrip_preserves_and_replaces_settings() {
        let directory = test_directory();
        let path = directory.join("settings.cfg");
        let expected = UserSettings {
            ui_scale: MAX_UI_SCALE,
            show_fps: true,
        };
        save_to(&path, &UserSettings::default()).expect("initial save should succeed");
        save_to(&path, &expected).expect("replacement save should succeed");

        assert_eq!(
            load_from(&path).expect("saved settings should load"),
            expected
        );
        assert_eq!(
            std::fs::read_to_string(&path).expect("settings should be readable"),
            "version=1\nui_scale=1.25\nshow_fps=true\n"
        );
        assert!(!PathBuf::from(format!("{}.tmp", path.display())).exists());
        std::fs::remove_dir_all(directory).expect("test directory should be removable");
    }

    #[test]
    fn invalid_files_are_rejected_and_scale_is_sanitized() {
        let directory = test_directory();
        std::fs::create_dir_all(&directory).expect("test directory should be created");
        let path = directory.join("settings.cfg");

        std::fs::write(&path, "version=1\nui_scale=9.0\nshow_fps=true\n")
            .expect("test settings should be written");
        assert_eq!(
            load_from(&path).expect("out-of-range scale should be clamped"),
            UserSettings {
                ui_scale: MAX_UI_SCALE,
                show_fps: true,
            }
        );

        std::fs::write(&path, "version=1\nui_scale=NaN\nshow_fps=false\n")
            .expect("test settings should be written");
        assert_eq!(
            load_from(&path).expect("non-finite scale should use the default"),
            UserSettings::default()
        );

        std::fs::write(&path, "version=2\nui_scale=1.0\nshow_fps=false\n")
            .expect("test settings should be written");
        assert!(load_from(&path).is_err());
        std::fs::write(&path, "incomplete\n").expect("test settings should be written");
        assert!(load_from(&path).is_err());
        std::fs::remove_dir_all(directory).expect("test directory should be removable");
    }
}
