fn workload(iterations: u64) -> u64 {
    let mut count: u64 = 0;
    let mut state: u64 = 0;

    while count < iterations {
        count += 1;
        state += count;
        state /= 2;
    }

    state
}

fn main() {
    println!("{}", workload(500_000_000));
}
