use std::ffi::c_long;
use std::io::{self, Write};
use std::{env, process, thread};

use lab5::{CLIENT_INTERVAL, CLIENT_REQUESTS, IN_KEY, OUT_KEY, Queue};

fn read_word() -> io::Result<String> {
    if let Some(arg) = env::args().nth(1) {
        return Ok(arg);
    }

    print!("A word to translate: ");
    io::stdout().flush()?;

    let mut input = String::new();
    io::stdin().read_line(&mut input)?;

    Ok(input.trim().to_owned())
}

fn main() -> io::Result<()> {
    let pid = process::id();
    let word = read_word()?;

    if word.is_empty() {
        eprintln!("Empty request");
        return Ok(());
    }

    let (input, output) = match (Queue::open(IN_KEY), Queue::open(OUT_KEY)) {
        (Ok(i), Ok(o)) => (i, o),
        _ => {
            eprintln!("Haven't found queues");
            return Ok(());
        }
    };

    println!("Client {pid}, request: \"{word}\"");

    for i in 1..=CLIENT_REQUESTS {
        input.send(pid as c_long, &word)?;
        println!("[{pid}] wysłane {i}/{CLIENT_REQUESTS}");

        thread::sleep(CLIENT_INTERVAL);
    }

    for i in 1..=CLIENT_REQUESTS {
        let answer = output.recv(pid as c_long)?;
        println!(
            "[{pid}] odpowiedź {i}/{CLIENT_REQUESTS} (typ {}): {word} -> {}",
            answer.mtype, answer.text
        );
    }

    Ok(())
}
