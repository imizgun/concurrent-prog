use std::ffi::c_long;
use std::io;
use std::process;

use lab5::{IN_KEY, Queue, STOP_WORD};

fn main() -> io::Result<()> {
    let Ok(input) = Queue::open(IN_KEY) else {
        eprintln!("Haven't found queues");
        return Ok(());
    };

    input.send(process::id() as c_long, STOP_WORD)?;
    println!("Sent \"{STOP_WORD}\" to the server");

    Ok(())
}
