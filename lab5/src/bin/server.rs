use std::{io, thread};

use lab5::{ANY_TYPE, IN_KEY, OUT_KEY, Queue, SERVER_DELAY, translate};

fn main() -> io::Result<()> {
    let input = Queue::create(IN_KEY)?;
    let output = Queue::create(OUT_KEY)?;

    println!(
        "Server started (input queue: {}, output: {})",
        input.id(),
        output.id()
    );

    loop {
        let request = match input.recv(ANY_TYPE) {
            Ok(m) => m,
            Err(e) => {
                eprintln!("unable to get the request: {e}");
                continue;
            }
        };

        println!("<- PID {}: \"{}\"", request.mtype, request.text);

        thread::sleep(SERVER_DELAY);

        let answer = translate(&request.text);

        match output.send(request.mtype, answer) {
            Ok(()) => println!("-> PID {}: \"{}\"", request.mtype, answer),
            Err(e) => eprintln!("can't response to PID {}: {e}", request.mtype),
        }
    }
}
