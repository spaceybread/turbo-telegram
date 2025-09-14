use std::net::TcpStream;
use std::io::{Write, Read};
use std::thread;
use std::io;

fn main() {
    println!("Enter server IP:");
    let mut server_ip = String::new();
    io::stdin().read_line(&mut server_ip).unwrap();
    let server_ip = server_ip.trim();

    let mut stream = TcpStream::connect(format!("{}:12345", server_ip)).expect("Could not connect to server");
    println!("Connected to server!");

    let mut read_stream = stream.try_clone().unwrap();

    thread::spawn(move || {
        let mut buffer = [0; 512];
        loop {
            match read_stream.read(&mut buffer) {
                Ok(0) => break,
                Ok(n) => println!("> {}", String::from_utf8_lossy(&buffer[0..n])),
                Err(_) => break,
            }
        }
    });

    loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let input = input.trim();
        if input == "quit" { break; }
        stream.write_all(input.as_bytes()).unwrap();
    }
}

