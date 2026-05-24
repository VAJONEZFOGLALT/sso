mod process;
mod memory;

use std::io;
use std::process::Command;

fn get_pid() -> u32 {
    let output = Command::new("tasklist")
        .args(["/FI", "IMAGENAME eq SSOClient.exe"])
        .output()
        .unwrap();

    let text = String::from_utf8_lossy(&output.stdout);

    for line in text.lines() {
        if line.contains("SSOClient.exe") {
            let parts: Vec<&str> = line.split_whitespace().collect();
            return parts[1].parse().unwrap();
        }
    }

    panic!("SSO not found");
}

fn main() {
    let pid = get_pid();
    let handle = process::open(pid);

    let mut input = String::new();

    println!("Enter address (hex):");
    io::stdin().read_line(&mut input).unwrap();
    let address = usize::from_str_radix(input.trim(), 16).unwrap();

    input.clear();

    println!("1 = Read");
    println!("2 = Write +10");
    io::stdin().read_line(&mut input).unwrap();

    match input.trim() {
        "1" => {
            let value = memory::read_i32(handle, address);
            println!("Value: {}", value);
        }
        "2" => {
            let value = memory::read_i32(handle, address);
            let new_value = value + 10;

            memory::write_i32(handle, address, new_value);

            println!("Old: {}", value);
            println!("New: {}", new_value);
        }
        _ => println!("Invalid option"),
    }
}