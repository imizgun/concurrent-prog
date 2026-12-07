use std::ffi::{c_int, c_long, c_void};
use std::io::{self, ErrorKind};
use std::time::Duration;

pub const IN_KEY: libc::key_t = 0x6C61_6235; // "lab5"
pub const OUT_KEY: libc::key_t = 0x6C61_6236; // "lab6"

const PERMS: c_int = 0o666;

/// Any message in FIFO
pub const ANY_TYPE: c_long = 0;

pub const MAX_TEXT: usize = 64;

pub const NOT_FOUND: &str = "Nie znam takiego słowa";

pub const SERVER_DELAY: Duration = Duration::from_secs(2);

pub const CLIENT_REQUESTS: usize = 20;
pub const CLIENT_INTERVAL: Duration = Duration::from_secs(1);

pub const DICTIONARY: &[(&str, &str)] = &[
    ("pies", "dog"),
    ("kot", "cat"),
    ("dom", "house"),
    ("woda", "water"),
    ("książka", "book"),
    ("słońce", "sun"),
];

pub fn translate(word: &str) -> &'static str {
    let word = word.trim().to_lowercase();

    DICTIONARY
        .iter()
        .find(|(pl, _)| *pl == word)
        .map_or(NOT_FOUND, |(_, en)| en)
}

#[repr(C)]
struct RawMsg {
    mtype: c_long,
    mtext: [u8; MAX_TEXT]
}

impl RawMsg {
    fn empty() -> Self {
        Self {
            mtype: 0,
            mtext: [0; MAX_TEXT]
        }
    }
}

#[derive(Debug, Clone)]
pub struct Message {
    pub mtype: c_long,
    pub text: String
}

pub struct Queue {
    id: c_int
}

impl Queue {
    pub fn create(key: libc::key_t) -> io::Result<Self> {
        Self::get(key, libc::IPC_CREAT | PERMS)
    }

    pub fn open(key: libc::key_t) -> io::Result<Self> {
        Self::get(key, 0)
    }

    fn get(key: libc::key_t, flags: c_int) -> io::Result<Self> {
        let id = unsafe { libc::msgget(key, flags) };

        if id < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(Self { id })
    }

    pub fn id(&self) -> c_int {
        self.id
    }

    pub fn send(&self, mtype: c_long, text: &str) -> io::Result<()> {
        if mtype <= 0 {
            return Err(io::Error::new(
                ErrorKind::InvalidInput,
                "mtype must be positive",
            ));
        }

        let bytes = text.as_bytes();
        if bytes.len() > MAX_TEXT {
            return Err(io::Error::new(
                ErrorKind::InvalidInput,
                format!("content is longer than {MAX_TEXT} bytes"),
            ));
        }

        let mut msg = RawMsg::empty();
        msg.mtype = mtype;
        msg.mtext[..bytes.len()].copy_from_slice(bytes);

        loop {
            let rc = unsafe {
                libc::msgsnd(
                    self.id,
                    (&raw const msg).cast::<c_void>(),
                    bytes.len(),
                    0,
                )
            };

            if rc == 0 {
                return Ok(());
            }

            let err = io::Error::last_os_error();
            
            if err.kind() != ErrorKind::Interrupted {
                return Err(err);
            }
        }
    }

    pub fn recv(&self, mtype: c_long) -> io::Result<Message> {
        let mut msg = RawMsg::empty();

        loop {
            let len = unsafe {
                libc::msgrcv(
                    self.id,
                    (&raw mut msg).cast::<c_void>(),
                    MAX_TEXT,
                    mtype,
                    libc::MSG_NOERROR,
                )
            };

            if len >= 0 {
                let text = String::from_utf8_lossy(&msg.mtext[..len as usize]).into_owned();
                
                return Ok(Message {
                    mtype: msg.mtype,
                    text,
                });
            }

            let err = io::Error::last_os_error();
            
            if err.kind() != ErrorKind::Interrupted {
                return Err(err);
            }
        }
    }
}
