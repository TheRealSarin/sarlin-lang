static mut OBSERVED: i64 = 0;


fn transform(value: i64) -> i64 {
    value * 3 + 7
}


fn observe(value: i64) {
    unsafe { OBSERVED += value };
}

fn main() {
    let calculate: fn(i64) -> i64 = transform;
    let listeners: Vec<fn(i64)> = vec![observe];
    let mut round = 0_i64;
    let mut checksum = 0_i64;

    while round < 100_000_000 {
        checksum += calculate(round % 97);
        for listener in &listeners {
            listener(round % 11);
        }
        round += 1;
    }

    println!("{checksum}");
    println!("{}", unsafe { OBSERVED });
}
