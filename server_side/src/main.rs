use std::net::{TcpListener, TcpStream};
use std::io::{Read, Write};
use std::thread;
use std::sync::{Arc, Mutex};

fn handle_client(mut stream: TcpStream, clients: Arc<Mutex<Vec<TcpStream>>>) {
    let mut buffer = [0; 512];
    loop {
        match stream.read(&mut buffer) {
            Ok(0) => break, 
            Ok(n) => {
                let message = &buffer[0..n];
                println!("Received: {}", String::from_utf8_lossy(message));

                // Broadcast to all other clients
                let clients = clients.lock().unwrap();
                for mut client in clients.iter() {
                    if client.peer_addr().unwrap() != stream.peer_addr().unwrap() {
                        let _ = client.write_all(message);
                    }
                }
            }
            Err(_) => break,
        }
    }
    println!("Connection closed: {}", stream.peer_addr().unwrap());
}

fn main() {
    let listener = TcpListener::bind("0.0.0.0:12345").unwrap();
    println!("Server listening on port 12345");

    let clients = Arc::new(Mutex::new(Vec::new()));

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let clients_clone = Arc::clone(&clients);
                clients.lock().unwrap().push(stream.try_clone().unwrap());
                thread::spawn(move || handle_client(stream, clients_clone));
            }
            Err(e) => {
                eprintln!("Connection failed: {}", e);
            }
        }
    }
}
