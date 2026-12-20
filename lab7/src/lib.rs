use std::ffi::{c_int, c_void};
use std::fmt;
use std::io::{self, Write};
use std::mem;

pub const SERVER_PORT: u16 = 9000;

pub const BUF_SIZE: usize = 64;

fn check(fd: c_int) -> io::Result<c_int> {
    if fd < 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(fd)
    }
}

#[derive(Clone, Copy)]
pub struct Addr(libc::sockaddr_in);

impl Addr {
    pub fn new(ip: libc::in_addr_t, port: u16) -> Self {
        Self(libc::sockaddr_in {
            sin_family: libc::AF_INET as libc::sa_family_t,
            sin_port: libc::htons(port),
            sin_addr: libc::in_addr {
                s_addr: libc::htonl(ip),
            },
            sin_zero: [0; 8],
        })
    }

    pub fn server() -> Self {
        Self::new(libc::INADDR_LOOPBACK, SERVER_PORT)
    }

    pub fn ephemeral() -> Self {
        Self::new(libc::INADDR_LOOPBACK, 0)
    }

    fn zeroed() -> Self {
        Self(unsafe { mem::zeroed() })
    }

    pub fn port(&self) -> u16 {
        libc::ntohs(self.0.sin_port)
    }

    pub fn ip(&self) -> libc::in_addr_t {
        libc::ntohl(self.0.sin_addr.s_addr)
    }

    fn as_ptr(&self) -> *const libc::sockaddr {
        &self.0 as *const libc::sockaddr_in as *const libc::sockaddr
    }

    fn as_mut_ptr(&mut self) -> *mut libc::sockaddr {
        &mut self.0 as *mut libc::sockaddr_in as *mut libc::sockaddr
    }

    fn size() -> libc::socklen_t {
        mem::size_of::<libc::sockaddr_in>() as libc::socklen_t
    }
}

impl PartialEq for Addr {
    fn eq(&self, other: &Self) -> bool {
        self.0.sin_addr.s_addr == other.0.sin_addr.s_addr && self.0.sin_port == other.0.sin_port
    }
}

impl Eq for Addr {}

impl fmt::Display for Addr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let o = self.ip().to_be_bytes();
        write!(f, "{}.{}.{}.{}:{}", o[0], o[1], o[2], o[3], self.port())
    }
}

pub struct Socket {
    fd: c_int,
}

impl Socket {
    pub fn new() -> io::Result<Self> {
        let fd = check(unsafe { libc::socket(libc::AF_INET, libc::SOCK_DGRAM, 0) })?;
        Ok(Self { fd })
    }

    pub fn bind(&self, addr: &Addr) -> io::Result<()> {
        check(unsafe { libc::bind(self.fd, addr.as_ptr(), Addr::size()) })?;
        Ok(())
    }

    /// Pyta jadro, jaki adres naprawde dostalo gniazdo (potrzebne po bind(0))
    pub fn local_addr(&self) -> io::Result<Addr> {
        let mut addr = Addr::zeroed();
        let mut len = Addr::size();
        check(unsafe { libc::getsockname(self.fd, addr.as_mut_ptr(), &mut len) })?;
        Ok(addr)
    }

    pub fn send_to(&self, bytes: &[u8], addr: &Addr) -> io::Result<()> {
        let sent = unsafe {
            libc::sendto(
                self.fd,
                bytes.as_ptr() as *const c_void,
                bytes.len(),
                0,
                addr.as_ptr(),
                Addr::size(),
            )
        };

        if sent < 0 {
            return Err(io::Error::last_os_error());
        }

        Ok(())
    }

    pub fn recv_from(&self, buf: &mut [u8]) -> io::Result<(usize, Addr)> {
        let mut from = Addr::zeroed();
        let mut len = Addr::size();

        let got = unsafe {
            libc::recvfrom(
                self.fd,
                buf.as_mut_ptr() as *mut c_void,
                buf.len(),
                0,
                from.as_mut_ptr(),
                &mut len,
            )
        };

        if got < 0 {
            return Err(io::Error::last_os_error());
        }

        Ok((got as usize, from))
    }
}

impl Drop for Socket {
    fn drop(&mut self) {
        unsafe { libc::close(self.fd) };
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Choice {
    Rock,
    Paper,
    Scissors,
}

impl Choice {
    pub fn wire(self) -> char {
        match self {
            Choice::Rock => 'K',
            Choice::Paper => 'P',
            Choice::Scissors => 'N',
        }
    }

    pub fn from_wire(c: char) -> Option<Self> {
        match c {
            'K' => Some(Choice::Rock),
            'P' => Some(Choice::Paper),
            'N' => Some(Choice::Scissors),
            _ => None,
        }
    }

    pub fn vs(self, other: Choice) -> Outcome {
        use Choice::*;

        match (self, other) {
            (a, b) if a == b => Outcome::Draw,
            (Rock, Scissors) | (Paper, Rock) | (Scissors, Paper) => Outcome::Win,
            _ => Outcome::Loss,
        }
    }
}

impl fmt::Display for Choice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Choice::Rock => "kamień",
            Choice::Paper => "papier",
            Choice::Scissors => "nożyce",
        };

        f.write_str(name)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    Win,
    Loss,
    Draw,
}

impl Outcome {
    pub fn wire(self) -> char {
        match self {
            Outcome::Win => 'W',
            Outcome::Loss => 'L',
            Outcome::Draw => 'D',
        }
    }

    pub fn from_wire(c: char) -> Option<Self> {
        match c {
            'W' => Some(Outcome::Win),
            'L' => Some(Outcome::Loss),
            'D' => Some(Outcome::Draw),
            _ => None,
        }
    }

    pub fn flip(self) -> Self {
        match self {
            Outcome::Win => Outcome::Loss,
            Outcome::Loss => Outcome::Win,
            Outcome::Draw => Outcome::Draw,
        }
    }
}

impl fmt::Display for Outcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Outcome::Win => "wygrana",
            Outcome::Loss => "przegrana",
            Outcome::Draw => "remis",
        };

        f.write_str(name)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Msg {
    Move(Choice),
    Koniec,
}

impl Msg {
    pub fn wire(self) -> String {
        match self {
            Msg::Move(c) => c.wire().to_string(),
            Msg::Koniec => "E".to_string(),
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim().to_uppercase();

        match text.as_str() {
            "K" | "KAMIEN" | "KAMIEŃ" => Some(Msg::Move(Choice::Rock)),
            "P" | "PAPIER" => Some(Msg::Move(Choice::Paper)),
            "N" | "NOZYCE" | "NOŻYCE" => Some(Msg::Move(Choice::Scissors)),
            "E" | "KONIEC" | "Q" => Some(Msg::Koniec),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reply {
    Round { opponent: Choice, outcome: Outcome },
    End,
    Busy,
}

impl Reply {
    pub fn wire(self) -> String {
        match self {
            Reply::Round { opponent, outcome } => {
                format!("R {} {}", opponent.wire(), outcome.wire())
            }
            Reply::End => "E".to_string(),
            Reply::Busy => "B".to_string(),
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.trim().split_whitespace();

        match parts.next()? {
            "R" => {
                let opponent = Choice::from_wire(parts.next()?.chars().next()?)?;
                let outcome = Outcome::from_wire(parts.next()?.chars().next()?)?;
                Some(Reply::Round { opponent, outcome })
            }
            "E" => Some(Reply::End),
            "B" => Some(Reply::Busy),
            _ => None,
        }
    }
}

pub fn ask_move() -> io::Result<Msg> {
    loop {
        print!("Twój wybór - [k]amień / [p]apier / [n]ożyce / [koniec]: ");
        io::stdout().flush()?;

        let mut line = String::new();

        if io::stdin().read_line(&mut line)? == 0 {
            println!();
            return Ok(Msg::Koniec);
        }

        match Msg::parse(&line) {
            Some(msg) => return Ok(msg),
            None => println!("Nie rozumiem. Wpisz k, p, n albo koniec."),
        }
    }
}