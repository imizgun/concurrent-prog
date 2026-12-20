use std::{sync::{Arc, Mutex}, thread};

const THREADS_COUNT: usize = 4;

fn main() {
    let vec: Arc<Vec<u64>> = Arc::new((0..=2_000_000).collect());
    let total = Arc::new(Mutex::new(0u64));

    let mut handlers = Vec::new();
    let len = vec.len();

    let parts: Vec<(usize, usize)> = (0..THREADS_COUNT)
        .map(|i| (i * len / THREADS_COUNT , (i + 1) * len / THREADS_COUNT))
        .collect();

    for (start, end) in parts {
        let data = Arc::clone(&vec);
        let count = Arc::clone(&total);
        
        handlers.push(thread::spawn(move || {
            let res: u64 = data[start..end].iter().sum();
            *count.lock().unwrap() += res;
        }))
    }

    for h in handlers {
        h.join().unwrap()
    }

    println!("Res: {}", *total.lock().unwrap());
    assert_eq!(*total.lock().unwrap(), vec.iter().sum::<u64>());
}
