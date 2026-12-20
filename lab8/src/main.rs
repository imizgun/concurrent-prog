use std::thread;

fn main() {
    let mut vec: Vec<u32> = vec![];
    let len = 2_000_001;

    for i in 0..=2_000_000 {
        vec.push(i);
    }

    let handler1 = thread::spawn(|| -> u32 {
        vec[..len / 2].into_iter().sum()
    });
    
    let handler2 = thread::spawn(|| -> u32 {
        vec[(len / 2)..].into_iter().sum()
    });
}
