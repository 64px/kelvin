use std::path::{Path, PathBuf};

pub fn shown(path: &Path) -> String {
    shown_under(path, home_dir().as_deref())
}

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .filter(|dir| !dir.as_os_str().is_empty())
}

fn shown_under(path: &Path, home: Option<&Path>) -> String {
    let Some(home) = home.filter(|dir| !dir.as_os_str().is_empty()) else {
        return path.display().to_string();
    };
    if path == home {
        return "~".to_owned();
    }
    match path.strip_prefix(home) {
        Ok(rest) if !rest.as_os_str().is_empty() => format!("~{}{}", std::path::MAIN_SEPARATOR_STR, rest.display()),
        _ => path.display().to_string(),
    }
}

#[cfg(test)]
mod tests {
    use std::path::{MAIN_SEPARATOR, PathBuf};

    use super::shown_under;

    #[test]
    fn shown_gives_the_home_form_only_under_home() {
        let home = PathBuf::from("/Users/a");
        let under = home.join("b");
        let sibling = PathBuf::from("/Users/ab").join("x");
        let tilde_b = format!("~{MAIN_SEPARATOR}b");
        let under_shown = under.display().to_string();
        let cases: [(PathBuf, Option<PathBuf>, String); 5] = [
            (under.clone(), Some(home.clone()), tilde_b),
            (home.clone(), Some(home.clone()), "~".to_owned()),
            (sibling.clone(), Some(home.clone()), sibling.display().to_string()),
            (under.clone(), Some(PathBuf::new()), under_shown.clone()),
            (under, None, under_shown),
        ];
        for (path, home, expected) in &cases {
            assert_eq!(shown_under(path, home.as_deref()), *expected, "path {path:?} under home {home:?}");
        }
    }
}
