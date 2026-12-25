use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

fn calculate(seed: u64, rounds: u64) -> u64 {
    let mut value = seed + 17;
    let mut round = 0;

    while round < rounds {
        value = value.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        value = value / 3 + value % 97;
        if value > 4_000_000_000 {
            value /= 11;
        }
        round += 1;
    }

    value
}

fn main() {
    let folder = PathBuf::from("sarlin_storage_pipeline_data");
    let mut paths = Vec::new();
    let mut totals: HashMap<&str, u64> = HashMap::from([
        ("bytes", 0),
        ("matching", 0),
        ("calculation", 0),
    ]);

    fs::create_dir_all(&folder).unwrap();

    for file_number in 0_u64..96 {
        let location = folder.join(format!("records_{file_number}.txt"));
        paths.push(location.clone());
        fs::write(&location, format!("storage pipeline file {file_number}")).unwrap();

        for record in 0_u64..160 {
            let result = calculate(file_number * 1000 + record, 80);
            let mut file = OpenOptions::new().create(true).append(true).open(&location).unwrap();
            writeln!(file, "record {record} result {result} payload alpha beta gamma").unwrap();
            totals.insert("calculation", totals["calculation"].wrapping_add(result));
        }
    }

    for location in &paths {
        let contents = fs::read_to_string(location).unwrap();
        totals.insert("bytes", totals["bytes"] + contents.len() as u64);
        if contents.contains("payload alpha beta gamma") && contents.starts_with("storage pipeline") {
            totals.insert("matching", totals["matching"] + 1);
        }
        let cleaned = contents.trim().replace("gamma", "delta");
        totals.insert("bytes", totals["bytes"] + cleaned.len() as u64);
    }

    let listed = fs::read_dir(&folder).unwrap().count();
    println!("{}", paths.len());
    println!("{listed}");
    println!("{}", totals["bytes"]);
    println!("{}", totals["matching"]);
    println!("{}", totals["calculation"]);

    for location in &paths {
        fs::remove_file(location).unwrap();
    }
    fs::remove_dir(folder).unwrap();
}
