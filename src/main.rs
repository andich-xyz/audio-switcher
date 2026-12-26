use std::env::{self};
use std::process::{Command, Stdio};

#[derive(Debug)]
struct Sink {
    id: i32,
    name: String,
    current: bool,
}

// ASCII color codes: https://en.wikipedia.org/wiki/ANSI_escape_code#8-bit
const RESET_COLOR: &str = "\x1B[38;5;m";
const ERROR: &str = "\x1B[38;5;1m";
const INFO: &str = "\x1B[38;5;4m";
// const COLOR_BLACK: &str = "\x1B[38;5;0m";
// const COLOR_GREEN: &str = "\x1B[38;5;4m";
// const COLOR_BROWN: &str = "\x1B[38;5;3m";
// const COLOR_PURPLE: &str = "\x1B[38;5;5m";
// const COLOR_CYAN: &str = "\x1B[38;5;6m";
// const COLOR_WHITE: &str = "\x1B[38;5;7m";

const RESET: &str = "\x1B[0m";
const BOLD: &str = "\x1B[1m";

fn main() {
    let output = Command::new("wpctl")
        .args(["list", "audio", "sinks"])
        .stdout(Stdio::piped()) // Tell the OS to record the command's output
        .output() // execute the command, wait for it to complete, then capture the output
        .unwrap(); // Blow up if the OS was unable to start the program

    // extract the raw bytes that we captured and interpret them as a string
    let stdout = String::from_utf8(output.stdout).unwrap();

    let mut sinks: Vec<Sink> = vec![];

    for entry in stdout.split("\n") {
        if entry.is_empty() {
            continue;
        }
        let entry_info = entry.split_whitespace().collect::<Vec<_>>();
        let entry_info_size = entry_info.iter().count();
        let id_string: String = String::from(entry_info[0]);
        let sink: Sink = Sink {
            id: id_string.parse().unwrap(),
            name: String::from(entry_info[1]),
            current: if entry_info_size == 4 { true } else { false },
        };
        sinks.push(sink);
    }
    let args: Vec<String> = env::args().collect();
    if args.iter().count() == 1 || &args[1] == "-h" || &args[1] == "--help" {
        display_help();
        return;
    };
    if args[1] == "list" {
        list_sinks(sinks);
        return;
    } else if args[1] == "switch" {
        if args.iter().count() < 3 {
            let info = format!(
                "{ERROR}{BOLD}Error:{RESET_COLOR}{RESET} \
                Audio sink was not provided. See the list of available sinks with \
                {INFO}audio-switcher list{RESET_COLOR}"
            );
            println!("{info}");
            return;
        }
        let device = &args[2];
        for sink in sinks {
            if &sink.name != device {
                continue;
            }
            if sink.current {
                return;
            }
            Command::new("wpctl")
                .args(["set-default", &sink.id.to_string()])
                .stdout(Stdio::piped()) // Tell the OS to record the command's output
                .output() // execute the command, wait for it to complete, then capture the output
                .unwrap(); // Blow up if the OS was unable to start the program;
        }
        return;
    }
    display_help();
}

fn display_help() {
    println!("Usage:\n\taudio_switcher [device_name] - Audio switching utility using wpctl.\n");
    let commands = [
        "Commands:",
        "list\t\tList all available audio sinks.",
        "switch\t\tSwitch to a specified audio sink.\tUsage: audio-switcher switch [sink]",
        "-h --help\tDisplay this help.",
    ];
    let commands_string: String = commands.join("\n\t");
    println!("{commands_string}");
}

fn list_sinks(sinks: Vec<Sink>) {
    for sink in sinks {
        let id = sink.id;
        let name = sink.name;
        print!("{id}");
        if sink.current {
            print!(" *");
        }
        print!("\t{name}");
        print!("\n");
    }
}
