use std::path::{Component, Path, PathBuf};

/// The app-owned Music directory inside an Apple application container.
pub(crate) struct MobileMusicRoot {
    current: PathBuf,
    parent: PathBuf,
}

fn normalized(path: &Path) -> PathBuf {
    path.strip_prefix("/private/var")
        .map_or_else(|_| path.to_path_buf(), |rest| Path::new("/var").join(rest))
}

fn is_container_id(value: &std::ffi::OsStr) -> bool {
    let Some(value) = value.to_str() else {
        return false;
    };
    value.len() == 36
        && value.bytes().enumerate().all(|(index, byte)| {
            if matches!(index, 8 | 13 | 18 | 23) {
                byte == b'-'
            } else {
                byte.is_ascii_hexdigit()
            }
        })
}

fn is_apple_container_parent(parent: &Path) -> bool {
    if parent == Path::new("/var/mobile/Containers/Data/Application") {
        return true;
    }
    if !parent.ends_with("data/Containers/Data/Application") {
        return false;
    }
    let Some(device) = parent.ancestors().nth(4) else {
        return false;
    };
    device.file_name().is_some_and(is_container_id)
        && device
            .parent()
            .is_some_and(|path| path.ends_with("Library/Developer/CoreSimulator/Devices"))
}

impl MobileMusicRoot {
    pub(crate) fn new(current: PathBuf) -> Result<Self, std::io::Error> {
        let invalid = || {
            std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "Expected an Apple app container Documents/Music directory",
            )
        };
        if !current.is_absolute()
            || current.to_str().is_none()
            || current
                .components()
                .any(|part| matches!(part, Component::ParentDir))
        {
            return Err(invalid());
        }
        let normalized = normalized(&current);
        let documents = normalized.parent().ok_or_else(invalid)?;
        let container = documents.parent().ok_or_else(invalid)?;
        let parent = container.parent().ok_or_else(invalid)?;
        if normalized.file_name() != Some("Music".as_ref())
            || documents.file_name() != Some("Documents".as_ref())
            || !container.file_name().is_some_and(is_container_id)
            || !is_apple_container_parent(parent)
        {
            return Err(invalid());
        }
        Ok(Self {
            current,
            parent: parent.to_path_buf(),
        })
    }

    pub(crate) fn rebase(&self, path: &Path) -> Option<PathBuf> {
        if !path.is_absolute()
            || path
                .components()
                .any(|part| matches!(part, Component::ParentDir))
        {
            return None;
        }
        let normalized = normalized(path);
        let relative = normalized.strip_prefix(&self.parent).ok()?;
        let mut components = relative.components();
        let Component::Normal(container) = components.next()? else {
            return None;
        };
        if !is_container_id(container)
            || components.next()? != Component::Normal("Documents".as_ref())
            || components.next()? != Component::Normal("Music".as_ref())
        {
            return None;
        }
        let remaining = components.as_path();
        let result = if remaining.as_os_str().is_empty() {
            self.current.clone()
        } else {
            self.current.join(remaining)
        };
        (result != path).then_some(result)
    }
}
