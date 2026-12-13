use std::io::{self, ErrorKind};

use lab6::{
    BYE, D1, D2, PW1_KEY, PW2_KEY, READY, ROUNDS, Role, SEM_KEY, Sems, Shm, W1, W2, ask_letter,
};

fn main() -> io::Result<()> {
    // The race for being Player 1: IPC_CREAT | IPC_EXCL is atomic, so exactly
    // one of the two processes creates the semaphore set and the other gets
    // EEXIST.
    let (sems, role) = match Sems::create_exclusive(SEM_KEY) {
        Ok(sems) => (sems, Role::One),
        Err(e) if e.kind() == ErrorKind::AlreadyExists => (Sems::open(SEM_KEY)?, Role::Two),
        Err(e) => return Err(e),
    };

    let (pw1, pw2) = match role {
        Role::One => {
            let pw1 = Shm::create(PW1_KEY)?;
            let pw2 = Shm::create(PW2_KEY)?;

            // Now that both segments exist, let Player 2 attach to them.
            sems.signal(READY)?;
            (pw1, pw2)
        }
        Role::Two => {
            // The set already existed, so we can wait on it; this P makes sure
            // we do not shmget a segment that is not created yet.
            sems.wait(READY)?;
            (Shm::open(PW1_KEY)?, Shm::open(PW2_KEY)?)
        }
    };

    println!(
        "Jestem Gracz {} (semafory: {}, PW1: {}, PW2: {})",
        role.number(),
        sems.id(),
        pw1.id(),
        pw2.id()
    );
    println!("Gra sie z {ROUNDS} tur. Te same litery - punkt dla Gracza 2, rozne - dla Gracza 1.");

    let mut score_one = 0_u32;
    let mut score_two = 0_u32;

    for round in 1..=ROUNDS {
        println!("\n===== Tura {round} z {ROUNDS} =====");

        let mine = ask_letter()?;

        // 1./2. write to own segment, then announce it;
        // 3./4. read the partner's segment, but only after his announcement.
        let theirs = match role {
            Role::One => {
                pw1.write_letter(mine);
                sems.signal(W1)?;

                println!("Zapisalem '{}' do PW1, czekam na Gracza 2...", mine as char);

                sems.wait(W2)?;
                pw2.read_letter()
            }
            Role::Two => {
                pw2.write_letter(mine);
                sems.signal(W2)?;

                println!("Zapisalem '{}' do PW2, czekam na Gracza 1...", mine as char);

                sems.wait(W1)?;
                pw1.read_letter()
            }
        };

        let (letter_one, letter_two) = match role {
            Role::One => (mine, theirs),
            Role::Two => (theirs, mine),
        };

        if letter_one == letter_two {
            score_two += 1;
        } else {
            score_one += 1;
        }

        let winner = if letter_one == letter_two { 2 } else { 1 };

        println!(
            "Gracz 1 wybral '{}', Gracz 2 wybral '{}' -> litery {}, ture wygral Gracz {winner}",
            letter_one as char,
            letter_two as char,
            if letter_one == letter_two {
                "te same"
            } else {
                "rozne"
            }
        );
        println!(
            "{} ture. Wynik sumaryczny: Gracz 1 - {score_one}, Gracz 2 - {score_two}",
            if winner == role.number() {
                "WYGRALEM"
            } else {
                "PRZEGRALEM"
            }
        );

        // Barrier: nobody starts the next round (and overwrites his segment)
        // before both players have finished reading in this one.
        match role {
            Role::One => {
                sems.signal(D1)?;
                sems.wait(D2)?;
            }
            Role::Two => {
                sems.signal(D2)?;
                sems.wait(D1)?;
            }
        }
    }

    println!("\n===== Koniec gry =====");
    println!("Wynik koncowy: Gracz 1 - {score_one}, Gracz 2 - {score_two}");

    let final_line = match score_one.cmp(&score_two) {
        std::cmp::Ordering::Equal => "Remis.".to_string(),
        _ => {
            let winner = if score_one > score_two { 1 } else { 2 };
            format!(
                "Cala gre wygral Gracz {winner} - czyli {}.",
                if winner == role.number() {
                    "ja"
                } else {
                    "przeciwnik"
                }
            )
        }
    };
    println!("{final_line}");

    match role {
        Role::One => {
            // Wait until Player 2 is really out of every semop, otherwise he
            // would get EIDRM from the kernel.
            sems.wait(BYE)?;

            // Both segments are removed by Shm::drop (owner == true).
            sems.remove()?;
            println!("Usunalem pamieci wspoldzielone i semafory.");
        }
        Role::Two => {
            sems.signal(BYE)?;
            println!("Zglosilem Graczowi 1, ze moze usunac obiekty IPC.");
        }
    }

    Ok(())
}
