use std::io;

use lab7::{Addr, BUF_SIZE, Msg, Outcome, Reply, Socket};

struct Player {
    addr: Addr,
    score: u32,
    choice: Option<Msg>,
}

impl Player {
    fn new(addr: Addr) -> Self {
        Self {
            addr,
            score: 0,
            choice: None,
        }
    }
}

fn print_scores(players: &[Player]) {
    println!(
        "   Punkty: Gracz 1 (port {}) = {} | Gracz 2 (port {}) = {}",
        players[0].addr.port(),
        players[0].score,
        players[1].addr.port(),
        players[1].score
    );
}

fn main() -> io::Result<()> {
    let sock = Socket::new()?;
    sock.bind(&Addr::server())?;

    println!(
        "Serwer nasłuchuje na {} - czekam na zgłoszenia graczy",
        sock.local_addr()?
    );

    let mut players: Vec<Player> = Vec::new();
    let mut round: u32 = 1;
    let mut buf = [0u8; BUF_SIZE];

    loop {
        let (n, from) = sock.recv_from(&mut buf)?;
        let text = String::from_utf8_lossy(&buf[..n]).into_owned();

        let Some(msg) = Msg::parse(&text) else {
            eprintln!("Nieznany komunikat {:?} od {from} - ignoruję", text.trim());
            continue;
        };

        let idx = match players.iter().position(|p| p.addr == from) {
            Some(i) => i,
            None if players.len() < 2 => {
                players.push(Player::new(from));
                println!("Gracz {} dołączył z {from}.", players.len());
                players.len() - 1
            }
            None => {
                println!("Odrzucam {from}: para graczy jest w komplecie");
                sock.send_to(Reply::Busy.wire().as_bytes(), &from)?;
                continue;
            }
        };

        if players[idx].choice.is_some() {
            println!("Gracz {} wybrał już w tej rundzie - ignoruję", idx + 1);
            continue;
        }

        players[idx].choice = Some(msg);

        match msg {
            Msg::Move(_) => println!("Runda {round}: Gracz {} dokonał wyboru.", idx + 1),
            Msg::Koniec => println!("Runda {round}: Gracz {} przysłał KONIEC.", idx + 1),
        }

        if players.len() < 2 {
            if msg == Msg::Koniec {
                sock.send_to(Reply::End.wire().as_bytes(), &from)?;
                println!("Gracz zrezygnował przed przyjściem drugiego. Stan początkowy.\n");
                players.clear();
                round = 1;
            }

            continue;
        }

        let (Some(first), Some(second)) = (players[0].choice, players[1].choice) else {
            continue;
        };

        players[0].choice = None;
        players[1].choice = None;

        match (first, second) {
            (Msg::Move(a), Msg::Move(b)) => {
                let outcome = a.vs(b);

                match outcome {
                    Outcome::Win => players[0].score += 1,
                    Outcome::Loss => players[1].score += 1,
                    Outcome::Draw => {}
                }

                sock.send_to(
                    Reply::Round {
                        opponent: b,
                        outcome,
                    }
                    .wire()
                    .as_bytes(),
                    &players[0].addr,
                )?;

                sock.send_to(
                    Reply::Round {
                        opponent: a,
                        outcome: outcome.flip(),
                    }
                    .wire()
                    .as_bytes(),
                    &players[1].addr,
                )?;

                let verdict = match outcome {
                    Outcome::Win => "wygrywa Gracz 1",
                    Outcome::Loss => "wygrywa Gracz 2",
                    Outcome::Draw => "remis",
                };

                println!("   Gracz 1: {a}, Gracz 2: {b} - {verdict}.");
                print_scores(&players);
                println!();

                round += 1;
            }

            _ => {
                for player in &players {
                    sock.send_to(Reply::End.wire().as_bytes(), &player.addr)?;
                }

                println!("   Koniec rozgrywki.");
                print_scores(&players);
                println!("   Zeruję punktację, czekam na nową parę graczy.\n");

                players.clear();
                round = 1;
            }
        }
    }
}
