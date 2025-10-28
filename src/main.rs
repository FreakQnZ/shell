use std::{env, io};
use std::io::Write;
use nix::sys::wait::{waitpid, WaitStatus};
use nix::unistd::{execve, fork, ForkResult};
use std::ffi::CString;
use std::path::PathBuf;
use std::env::var;
use std::os::unix::fs::PermissionsExt;

fn get_cmd(input: &str) -> Vec<&str> {
    let iter = input.split_whitespace();
    let cmd = iter.collect();
    cmd
}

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

fn find_cmd_in_path(cmd: &str) -> Option<PathBuf> {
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
fn run_cmd(cmd: &str, args: &[&str]) {
    let c_command = CString::new(cmd).expect("Failed to convert command to a CString");
    let mut c_args_vec = vec![c_command.clone()];
    for arg in args {
        c_args_vec.push(CString::new(*arg).expect("Failed to convert arg to a CString"));
    }

    let c_args: Vec<&CString> = c_args_vec.iter().collect();

    match unsafe { fork() } {
        Ok(ForkResult::Parent {child}) => {
            println!("Parent process, waiting for child {}", child);

            match waitpid(child, None) {
                Ok(WaitStatus::Exited(pid, status)) => {
                    println!("Child {} exited with status {}", pid, status);
                }
                Ok(WaitStatus::Signaled(pid, signal, _)) => {
                    println!("Child {} was killed by signal {:?}", pid, signal);
                }
                Ok(other) => {
                    println!("Child process changed state {:?}", other);
                }
                Err(e) => {
                    eprintln!("Error waiting for child process: {}", e);
                }
            }
        }

        Ok(ForkResult::Child) => {
            println!("In child process");
            let _ = execve::<&CString, &CString>(&c_command, &c_args, &[]);
            println!("Error executing command");
            // if let Err(e) = execve::<&CString, &CString>(&c_command, &c_args, &[]) {
            //     eprintln!("Error executing command: {}", e);
            // }
            std::process::exit(1)

        }

        Err(e) => {
            println!("Fork failed: {:?}", e);
        }
    }

}

fn change_directory(args: &[&str]) {
    let new_dir;
    match args.len() {
        1 => {
            new_dir = PathBuf::from(var("HOME").expect("HOME environment variable not found"));
        }

        2 => {
            new_dir = PathBuf::from(args[1]);
        }

        _ => {
            println!("cd: too many arguments");
            return;
        }
    }

    match env::set_current_dir(&new_dir) {
        Ok(_) => {
            println!("Change directory to {}", new_dir.display()); // Debug dev print statement
        }
        Err(e) => {
            println!("Error changing directory: {} {}", e, new_dir.display());
        }
    }
}

fn main() {
    loop {
        // REPL loop thingy
        print!("> ");
        io::stdout().flush().expect("Failed to flush stdout");

        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read line");
        let input = input.trim();

        let args = get_cmd(input);

        if args.is_empty() {
            continue;
        }

        println!("{}", env::current_dir().unwrap().display()); // Debug dev print statement

        match args[0] {
            "exit" => {
                break;
            }
            "cd" => {
                change_directory(&args)
            }
            command => {
                let cmd = find_cmd_in_path(command);
                match cmd {
                    Some(path) => {
                        println!("Dir is {}", path.display());
                        run_cmd(&path.to_str().expect("Error Converting PathBuf to Str"), &args[1..])
                    }
                    None => {
                        println!("Command not found: {}", input);
                    }
                }
            }
        }

    }
}
