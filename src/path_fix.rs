use std::{
    fs::{self, read_dir, remove_dir, remove_file},
    path::{Path, PathBuf},
};

wit_bindgen::generate!({ world: "plugin" });

struct Plugin;

impl Guest for Plugin {
    fn restructure(path: String) {
        let keywords = vec!["archive", "red4ext", "bin", "r6"];
        let ignore_extensions = vec!["txt"];

        rebuild_dirs(path.clone(), keywords);
        remove_files(path.clone(), ignore_extensions);
    }

    fn override_deployment() -> bool {
        false
    }

    fn override_launch() -> bool {
        false
    }

    fn pre_hook(_game_name: _rt::String) -> ::core::result::Result<(), _rt::String> {
        Ok(())
    }

    fn post_hook(
        _game_name: _rt::String,
        _mod_list: ::core::option::Option<_rt::Vec<_rt::String>>,
    ) -> ::core::result::Result<(), _rt::String> {
        Ok(())
    }

    fn toggle_mod(
        _game_name: _rt::String,
        _mod_name: _rt::String,
        _installation_path: _rt::String,
    ) -> ::core::result::Result<(), _rt::String> {
        Ok(())
    }

    fn toggle_mods(
        _game_name: _rt::String,
        _mod_list: _rt::Vec<_rt::String>,
        _installation_path: _rt::String,
    ) -> ::core::result::Result<(), _rt::String> {
        Ok(())
    }

    fn get_launch_funcs(_game_name: _rt::String) -> _rt::Vec<LaunchOption> {
        Vec::new()
    }
}

export!(Plugin);

fn find_dirs_with_keyword(keywords: &Vec<&str>, src: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(src) else {
        return Vec::new();
    };

    entries
        .flatten()
        .map(|entries| entries.path())
        .filter(|path| path.is_dir())
        .flat_map(|path| match path.file_name() {
            Some(name)
                if keywords
                    .iter()
                    .any(|keyword| name.eq_ignore_ascii_case(keyword)) =>
            {
                vec![path]
            }
            _ => find_dirs_with_keyword(keywords, &path),
        })
        .collect()
}

fn rebuild_dirs(path: String, keywords: Vec<&str>) {
    let root = Path::new(&path);

    for keyword_dir in find_dirs_with_keyword(&keywords, root) {
        let Some(name) = keyword_dir.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        let keyword_dest = root.join(name.to_lowercase());

        // Checking if the path is correct
        if keyword_dest == keyword_dir {
            continue;
        }

        move_merge_dirs(&keyword_dir, &keyword_dest);

        let mut dir = keyword_dir.parent().unwrap_or(root);
        while dir != root && remove_dir(dir).is_ok() {
            dir = dir.parent().unwrap_or(root);
        }
    }
}

fn find_files_with_extension(extensions: &Vec<&str>, src: &Path) -> Vec<PathBuf> {
    let Ok(entries) = read_dir(src) else {
        return vec![];
    };

    entries
        .flatten()
        .map(|entry| entry.path())
        .flat_map(|path| {
            if path.is_dir() {
                find_files_with_extension(extensions, &path)
            } else if path.extension().is_some_and(|extension| {
                extensions
                    .iter()
                    .any(|pattern| extension.eq_ignore_ascii_case(pattern))
            }) {
                vec![path]
            } else {
                vec![]
            }
        })
        .collect()
}

fn remove_files(path: String, extensions: Vec<&str>) {
    for entry in find_files_with_extension(&extensions, Path::new(&path)) {
        if entry.exists() {
            if let Err(e) = remove_file(&entry) {
                eprintln!("[Err] unable to remove {:#?}: {e}", entry);
            }
        }
    }
}

fn move_merge_dirs(src: &Path, dest: &Path) {
    if !dest.exists() {
        if let Err(e) = fs::rename(&src, &dest) {
            eprintln!("[Err] unable to move {:#?}: {e}", src);
        };
        return;
    }

    if !(src.is_dir() && dest.is_dir()) {
        return;
    }

    if let Ok(entries) = fs::read_dir(&src) {
        for entry in entries.flatten() {
            move_merge_dirs(&entry.path(), &dest.join(entry.file_name()));
        }
    };
    let _ = remove_dir(src);
}
