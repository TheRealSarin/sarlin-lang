use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

struct Kinematics {
    x: u64,
    y: u64,
    speed_x: u64,
    speed_y: u64,
    forward_x: bool,
    forward_y: bool,
}

impl Kinematics {
    fn advance(&mut self) {
        if self.forward_x {
            self.x += self.speed_x;
            if self.x > 100_000 {
                self.x = 100_000;
                self.forward_x = false;
            }
        } else if self.x > self.speed_x {
            self.x -= self.speed_x;
        } else {
            self.x = 0;
            self.forward_x = true;
        }

        if self.forward_y {
            self.y += self.speed_y;
            if self.y > 75_000 {
                self.y = 75_000;
                self.forward_y = false;
            }
        } else if self.y > self.speed_y {
            self.y -= self.speed_y;
        } else {
            self.y = 0;
            self.forward_y = true;
        }
    }
}

struct Vitality {
    health: u64,
    energy: u64,
}

impl Vitality {
    fn update(&mut self, cost: u64) {
        if self.health > cost {
            self.health -= cost;
        } else {
            self.health = 1_000;
        }
        if self.energy > cost * 2 {
            self.energy -= cost * 2;
        } else {
            self.energy = 500;
        }
    }
}

struct Agent {
    kinematics: Kinematics,
    vitality: Vitality,
    identifier: u64,
    faction: String,
    score: u64,
}

impl Agent {
    fn update(&mut self, tick: u64) -> u64 {
        self.kinematics.advance();
        self.vitality.update(tick % 9 + 1);
        self.score = (self.score + terrain(self.identifier + tick + self.kinematics.x, 24))
            % 1_000_000_007;
        self.score
            + self.kinematics.x
            + self.kinematics.y
            + self.vitality.health
            + self.vitality.energy
    }
}

fn terrain(seed: u64, rounds: u64) -> u64 {
    let mut value = seed % 1_000_003;
    let mut round = 0;
    while round < rounds {
        value = (value * 48_271 + 12_345) % 1_000_003;
        round += 1;
    }
    value
}

fn faction_for(position: u64) -> String {
    match position % 4 {
        0 => "red",
        1 => "blue",
        2 => "green",
        _ => "gold",
    }
    .to_owned()
}

fn spawn_agents(count: u64) -> Vec<Box<Agent>> {
    let mut agents = Vec::new();
    for position in 0..count {
        agents.push(Box::new(Agent {
            identifier: position,
            faction: faction_for(position),
            score: 0,
            kinematics: Kinematics {
                x: position * 31 % 100_000,
                y: position * 17 % 75_000,
                speed_x: position % 13 + 1,
                speed_y: position % 11 + 1,
                forward_x: true,
                forward_y: true,
            },
            vitality: Vitality {
                health: 700 + position % 301,
                energy: 300 + position % 201,
            },
        }));
    }
    agents
}

fn save_snapshot(files: &[PathBuf], tick: u64, checksum: u64, scores: &HashMap<String, u64>) {
    let line = format!(
        "tick={tick}|checksum={checksum}|red={}|blue={}|green={}|gold={}",
        scores["red"], scores["blue"], scores["green"], scores["gold"]
    );
    for location in files {
        let mut file = OpenOptions::new().append(true).open(location).unwrap();
        writeln!(file, "{line}").unwrap();
    }
}

fn simulate(
    agents: &mut [Box<Agent>],
    files: &[PathBuf],
    ticks: u64,
    scores: &mut HashMap<String, u64>,
) -> u64 {
    let mut checksum = 0_u64;
    for tick in 0..ticks {
        for agent in agents.iter_mut() {
            let contribution = agent.update(tick);
            checksum = checksum.wrapping_add(contribution) % 18_446_744_073_709_551_557;
            let score = scores.get_mut(&agent.faction).unwrap();
            *score = (*score + contribution) % 1_000_000_007;
        }
        if tick % 40 == 0 {
            save_snapshot(files, tick, checksum, scores);
        }
    }
    checksum
}

fn path_checksum(location: &Path) -> u64 {
    let current = std::env::current_dir().unwrap();
    location.file_name().unwrap().to_string_lossy().len() as u64
        + location.extension().unwrap().to_string_lossy().len() as u64
        + location.parent().unwrap().to_string_lossy().len() as u64
        + current.join(location).to_string_lossy().len() as u64
}

fn main() {
    let root = PathBuf::from("sarlin_game_save_pipeline_data");
    let saves = root.join("saves");
    let logs = root.join("logs");
    let mut files = Vec::new();
    let mut scores: HashMap<String, u64> = ["red", "blue", "green", "gold"]
        .iter()
        .map(|name| ((*name).to_owned(), 0))
        .collect();

    fs::create_dir_all(&saves).unwrap();
    fs::create_dir_all(&logs).unwrap();
    for zone in 0_u64..8 {
        let location = saves.join(format!("zone_{zone}.save"));
        fs::write(&location, format!("SARLIN_SAVE|zone={zone}")).unwrap();
        files.push(location);
    }

    let mut agents = spawn_agents(4_096);
    let checksum = simulate(&mut agents, &files, 1_600, &mut scores);
    let mut bytes = 0_u64;
    let mut sections = 0_u64;
    let mut validated = 0_u64;
    let mut paths_total = 0_u64;

    for location in &files {
        let contents = fs::read_to_string(location).unwrap();
        let normalized = contents.trim().replace("checksum", "state");
        let pieces: Vec<&str> = normalized.split('|').collect();
        bytes += fs::metadata(location).unwrap().len() + normalized.len() as u64;
        sections += pieces.len() as u64;
        if contents.starts_with("SARLIN_SAVE") && contents.contains("tick=1560") {
            validated += 1;
        }
        paths_total += path_checksum(location);
    }

    let manifest = logs.join("manifest.txt");
    fs::write(
        &manifest,
        format!("files={}|agents={}|checksum={checksum}", files.len(), agents.len()),
    )
    .unwrap();
    let manifest_copy = fs::read_to_string(&manifest).unwrap().to_uppercase();

    println!("{}", agents.len());
    println!("{}", fs::read_dir(&saves).unwrap().count());
    println!("{bytes}");
    println!("{sections}");
    println!("{validated}");
    println!("{paths_total}");
    println!("{}", manifest_copy.len());
    println!("{}", scores["red"] + scores["blue"] + scores["green"] + scores["gold"]);
    println!("{checksum}");

    for location in &files {
        fs::remove_file(location).unwrap();
    }
    fs::remove_file(manifest).unwrap();
    fs::remove_dir(saves).unwrap();
    fs::remove_dir(logs).unwrap();
    fs::remove_dir(root).unwrap();
}
