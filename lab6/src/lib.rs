use std::ffi::{c_int, c_short, c_ushort, c_void};
use std::io::{self, ErrorKind, Write};
use std::ptr;

/// Set of semaphores shared by both players; also decides who is Player 1.
pub const SEM_KEY: libc::key_t = 0x6C62_3600; // "lb6\0"
/// PW1 - Player 1 writes here, Player 2 reads.
pub const PW1_KEY: libc::key_t = 0x6C62_3601;
/// PW2 - Player 2 writes here, Player 1 reads.
pub const PW2_KEY: libc::key_t = 0x6C62_3602;

const PERMS: c_int = 0o666;

/// One shared letter per segment.
const SEG_SIZE: usize = 1;

pub const ROUNDS: u32 = 3;

pub const LETTERS: [u8; 3] = *b"ABC";

// --- Semaphore indices inside the set. All of them start at 0 and are used as
// --- signals ("wait until the partner is done"), not as mutexes.

/// V by Player 1: "PW1 is written".
pub const W1: c_ushort = 0;
/// V by Player 2: "PW2 is written".
pub const W2: c_ushort = 1;
/// V by Player 1: "I have read PW2, the round is over for me".
pub const D1: c_ushort = 2;
/// V by Player 2: "I have read PW1, the round is over for me".
pub const D2: c_ushort = 3;
/// V by Player 2: "I am leaving, the IPC objects can be removed".
pub const BYE: c_ushort = 4;
/// V by Player 1: "both shared memory segments exist, you may attach".
pub const READY: c_ushort = 5;

pub const SEM_COUNT: c_int = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// Won the race, created the IPC objects, cleans them up.
    One,
    /// Found the semaphore set already there.
    Two,
}

impl Role {
    pub fn number(self) -> u8 {
        match self {
            Role::One => 1,
            Role::Two => 2,
        }
    }
}

/// System V semaphore set.
pub struct Sems {
    id: c_int,
}

impl Sems {
    /// Atomically creates the set. `ErrorKind::AlreadyExists` (EEXIST) means the
    /// other process won the race, i.e. we are Player 2.
    pub fn create_exclusive(key: libc::key_t) -> io::Result<Self> {
        Self::get(key, SEM_COUNT, libc::IPC_CREAT | libc::IPC_EXCL | PERMS)
    }

    pub fn open(key: libc::key_t) -> io::Result<Self> {
        Self::get(key, 0, PERMS)
    }

    fn get(key: libc::key_t, nsems: c_int, flags: c_int) -> io::Result<Self> {
        let id = unsafe { libc::semget(key, nsems, flags) };

        if id < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(Self { id })
    }

    pub fn id(&self) -> c_int {
        self.id
    }

    /// P operation: blocks in the kernel while the counter is 0 (no busy waiting).
    pub fn wait(&self, num: c_ushort) -> io::Result<()> {
        self.op(num, -1)
    }

    /// V operation: wakes the partner up.
    pub fn signal(&self, num: c_ushort) -> io::Result<()> {
        self.op(num, 1)
    }

    /// `sem_flg` is deliberately 0: with SEM_UNDO the kernel would roll our
    /// signals back when the process exits, and they are messages, not locks.
    fn op(&self, num: c_ushort, delta: c_short) -> io::Result<()> {
        let mut buf = libc::sembuf {
            sem_num: num,
            sem_op: delta,
            sem_flg: 0,
        };

        loop {
            if unsafe { libc::semop(self.id, &raw mut buf, 1) } == 0 {
                return Ok(());
            }

            let err = io::Error::last_os_error();

            // A signal interrupted the sleep - retry the same operation.
            if err.kind() != ErrorKind::Interrupted {
                return Err(err);
            }
        }
    }

    pub fn remove(&self) -> io::Result<()> {
        let rc = unsafe { libc::semctl(self.id, 0, libc::IPC_RMID) };

        if rc < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}

/// System V shared memory segment, attached to our address space.
pub struct Shm {
    id: c_int,
    ptr: *mut u8,
    /// Only Player 1 owns the segments and removes them at the end.
    owner: bool,
}

impl Shm {
    pub fn create(key: libc::key_t) -> io::Result<Self> {
        Self::get(key, libc::IPC_CREAT | PERMS, true)
    }

    pub fn open(key: libc::key_t) -> io::Result<Self> {
        Self::get(key, PERMS, false)
    }

    fn get(key: libc::key_t, flags: c_int, owner: bool) -> io::Result<Self> {
        let id = unsafe { libc::shmget(key, SEG_SIZE, flags) };

        if id < 0 {
            return Err(io::Error::last_os_error());
        }

        let ptr = unsafe { libc::shmat(id, ptr::null(), 0) };

        // shmat reports failure as -1, not as a null pointer.
        if ptr as isize == -1 {
            let err = io::Error::last_os_error();

            if owner {
                unsafe { libc::shmctl(id, libc::IPC_RMID, ptr::null_mut()) };
            }
            return Err(err);
        }

        Ok(Self {
            id,
            ptr: ptr.cast::<u8>(),
            owner,
        })
    }

    pub fn id(&self) -> c_int {
        self.id
    }

    /// `volatile` so that the compiler cannot drop a store it considers dead:
    /// it does not know another process is watching this byte.
    pub fn write_letter(&self, letter: u8) {
        unsafe { self.ptr.write_volatile(letter) }
    }

    pub fn read_letter(&self) -> u8 {
        unsafe { self.ptr.read_volatile() }
    }
}

impl Drop for Shm {
    fn drop(&mut self) {
        unsafe {
            libc::shmdt(self.ptr.cast::<c_void>());

            if self.owner {
                libc::shmctl(self.id, libc::IPC_RMID, ptr::null_mut());
            }
        }
    }
}

/// Asks for A, B or C until the input is valid.
pub fn ask_letter() -> io::Result<u8> {
    loop {
        print!("Twoja litera (A/B/C): ");
        io::stdout().flush()?;

        let mut line = String::new();

        if io::stdin().read_line(&mut line)? == 0 {
            return Err(io::Error::new(ErrorKind::UnexpectedEof, "stdin closed"));
        }

        let answer = line.trim().to_ascii_uppercase().into_bytes();

        if answer.len() == 1 && LETTERS.contains(&answer[0]) {
            return Ok(answer[0]);
        }

        println!("Wpisz dokladnie jedna litere: A, B lub C.");
    }
}
