use std::io;

use lab7::{Addr, BUF_SIZE, Msg, Outcome, Reply, Socket, ask_move};

fn main() -> io::Result<()> {
    let sock = Socket::new()?;

    sock.bind(&Addr::ephemeral())?;

    let me = sock.local_addr()?;
    let server = Addr::server();

    println!("Klient gra z {me}, serwer: {server}.");

    let mut my_score: u32 = 0;
    let mut opponent_score: u32 = 0;
    let mut round: u32 = 1;
    let mut buf = [0u8; BUF_SIZE];

    loop {
        println!("\n--- Runda {round} ---");

        let msg = ask_move()?;
        sock.send_to(msg.wire().as_bytes(), &server)?;

        match msg {
            Msg::Move(choice) => println!("Wysłano: {choice}. Czekam na drugiego gracza..."),
            Msg::Koniec => println!("Wysłano KONIEC. Czekam na potwierdzenie serwera..."),
        }

        let reply = loop {
            let (n, from) = sock.recv_from(&mut buf)?;

            if from != server {
                eprintln!("Datagram z obcego adresu {from} - ignoruję");
                continue;
            }

            let text = String::from_utf8_lossy(&buf[..n]).into_owned();

            match Reply::parse(&text) {
                Some(reply) => break reply,
                None => eprintln!("Nieczytelna odpowiedź {:?} - ignoruję.", text.trim()),
            }
        };

        match reply {
            Reply::Round { opponent, outcome } => {
                match outcome {
                    Outcome::Win => my_score += 1,
                    Outcome::Loss => opponent_score += 1,
                    Outcome::Draw => {}
                }

                println!("Przeciwnik wybrał: {opponent} - {outcome}.");
                println!("Punkty: ty = {my_score}, przeciwnik = {opponent_score}.");

                round += 1;
            }

            Reply::End => {
                println!("Serwer zakończył rozgrywkę.");
                println!("Wynik końcowy: ty = {my_score}, przeciwnik = {opponent_score}.");
                break;
            }

            Reply::Busy => {
                println!("Serwer ma już parę graczy - spróbuj później.");
                break;
            }
        }
    }

    Ok(())
}
