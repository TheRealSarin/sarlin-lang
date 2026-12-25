use std::collections::HashMap;

fn update_count(counts: &mut HashMap<&'static str, i64>, name: &'static str) {
    let value = counts.get_mut(name).unwrap();
    *value += 1;
}

fn workload(rounds: i64) -> i64 {
    let weights: Vec<i64> = vec![3, 7, 11, 17, 23, 31, 43, 59];
    let mut counts: HashMap<&'static str, i64> = HashMap::from([
        ("high", 0),
        ("low", 0),
        ("even_position", 0),
        ("odd_position", 0),
    ]);
    let mut round: i64 = 0;
    let mut state: i64 = 17;
    let mut checksum: i64 = 0;
    let mut position: i64;

    while round < rounds {
        position = 0;

        for weight in &weights {
            state += weight * (position + 1);

            if state > 1_000_000 {
                state /= 3;
                update_count(&mut counts, "high");
            } else {
                state += 7;
                update_count(&mut counts, "low");
            }

            if position / 2 * 2 == position {
                update_count(&mut counts, "even_position");
            } else {
                update_count(&mut counts, "odd_position");
            }

            checksum += state;
            position += 1;
        }

        round += 1;
    }

    println!(
        "high={} low={} even_position={} odd_position={}",
        counts["high"], counts["low"], counts["even_position"], counts["odd_position"]
    );
    checksum
}

fn main() {
    println!("{}", workload(7_500_000));
}
