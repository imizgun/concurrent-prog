use std::io::{self, ErrorKind};
use std::{process, thread};

use lab5::{
    ANY_TYPE, IN_KEY, OUT_KEY, QueueGuard, SERVER_DELAY, STOP_WORD, install_stop_handlers,
    stop_requested, translate,
};

fn main() -> io::Result<()> {
    let in_guard = QueueGuard::create(IN_KEY)?;
    let out_guard = QueueGuard::create(OUT_KEY)?;

    let input = in_guard.queue();
    let output = out_guard.queue();

    install_stop_handlers()?;

    println!(
        "Server started PID: {}, (input queue: {}, output: {})",
        process::id(),
        input.id(),
        output.id()
    );

    while !stop_requested() {
        let request = match input.recv(ANY_TYPE) {
            Ok(m) => m,
            // SIGINT/SIGTERM
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(e) => {
                eprintln!("unable to get the request: {e}");
                continue;
            }
        };

        if request.text.trim() == STOP_WORD {
            println!("<- PID {}: \"{STOP_WORD}\"", request.mtype);
            break;
        }

        println!("<- PID {}: \"{}\"", request.mtype, request.text);

        thread::sleep(SERVER_DELAY);

        let answer = translate(&request.text);

        match output.send(request.mtype, answer) {
            Ok(()) => println!("-> PID {}: \"{}\"", request.mtype, answer),
            Err(e) => eprintln!("can't response to PID {}: {e}", request.mtype),
        }
    }

    println!("Shutting down, removing both queues");

    Ok(())
}
