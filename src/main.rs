use std::{
    env,
    io::{Write, stdin, stdout},
    path::Path,
    process::{Child, Command, Stdio},
};

fn main() {
    'repl: loop {


        let loc = match env::current_dir() {
            Ok(path) => path
                .file_name()
                .map(|n| format!("{}/", n.to_string_lossy()))
                .unwrap_or_else(|| path.display().to_string()),
            Err(_) => String::from("?"),
        };

        print!("aidark-shell@{} > ", loc.to_lowercase());
        let _ = stdout().flush();

        let mut input = String::new();
        if stdin().read_line(&mut input).unwrap() == 0 {
            break;
        }

        let mut commands = input.trim().split(" | ").peekable();
        let mut prev_command: Option<Child> = None;
        let mut children: Vec<Child> = Vec::new();

        while let Some(cmd_str) = commands.next() {
            //  trim input
            let mut parts = cmd_str.trim().split_whitespace();
            let Some(program) = parts.next() else {
                continue;
            };

            match program {
                "cd" => {
                    let new_dir = parts.next().unwrap_or("/");
                    if let Err(e) = env::set_current_dir(Path::new(new_dir)) {
                        eprintln!("cd: {e}");
                    }
                    prev_command = None;
                    continue;
                }
                "exit" => break 'repl,
                _ => {
                    let stdin = match prev_command.take() {
                        Some(mut child) => child
                            .stdout
                            .take()
                            .map(Stdio::from)
                            .unwrap_or_else(Stdio::inherit),
                        None => Stdio::inherit(),
                    };

                    let stdout = if commands.peek().is_some() {
                        Stdio::piped()
                    } else {
                        Stdio::inherit()
                    };

                    match Command::new(program)
                        .args(parts)
                        .stdin(stdin)
                        .stdout(stdout)
                        .spawn()
                    {
                        Ok(child) => prev_command = Some(child),
                        Err(e) => {
                            eprintln!("aidark-shell: {e}");
                            prev_command = None;
                            break;
                        }
                    }
                }
            }
        }

        if let Some(last) = prev_command {
            children.push(last);
        }

        for mut child in children {
            let _ = child.wait();
        }
    }
}
