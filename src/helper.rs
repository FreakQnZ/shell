use std::env;
use std::env::var;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

fn is_executable(path: &PathBuf) -> bool {
    if !path.is_file() {
        return false;
    }

    match path.metadata() {
        Ok(metadata) => {
            let permissions = metadata.permissions();
            permissions.mode() & 0o111 != 0
        }
        Err(_) => false,
    }
}

pub fn find_cmd_in_path(cmd: &str) -> Option<PathBuf> {
    if cmd.contains('/') {
        let path = PathBuf::from(cmd);
        return if is_executable(&path) {
            Some(path)
        } else {
            None
        }
    }

    let paths = var("PATH");
    match paths {
        Ok(paths) => {
            for p in paths.split(':') {
                let mut full_path = PathBuf::from(p);
                full_path.push(cmd);
                if is_executable(&full_path) {
                    return Some(full_path);
                }
            }
        }

        Err(_) => {
            return None;
        }
    }
    None
}

pub fn change_directory(args: &[String]) {
    let new_dir;
    match args.len() {
        1 => {
            new_dir = PathBuf::from(var("HOME").expect("HOME environment variable not found"));
        }

        2 => {
            new_dir = PathBuf::from(args[1].clone());
        }

        _ => {
            println!("cd: too many arguments");
            return;
        }
    }

    match env::set_current_dir(&new_dir) {
        Ok(_) => {
            // println!("Change directory to {}", new_dir.display()); // Debug dev print statement
        }
        Err(e) => {
            println!("Error changing directory: {} {}", new_dir.display(), e);
        }
    }
}