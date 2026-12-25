use std::cell::RefCell;
use std::rc::Rc;

struct Position {
    x: i64,
    y: i64,
}

impl Position {
    fn move_by(&mut self, change_x: i64, change_y: i64) {
        self.x += change_x;
        self.y += change_y;
    }
}

struct Velocity {
    x: i64,
    y: i64,
}

struct Motion {
    position: Position,
    velocity: Velocity,
}

impl Motion {
    fn step(&mut self) {
        self.position.move_by(self.velocity.x, self.velocity.y);
    }
}

struct Entity {
    motion: Motion,
    energy: i64,
}

impl Entity {
    fn new() -> Self {
        Self {
            motion: Motion {
                position: Position { x: 0, y: 0 },
                velocity: Velocity { x: 3, y: 7 },
            },
            energy: 100,
        }
    }

    fn update(&mut self) {
        self.motion.step();
        if self.energy > 0 {
            self.energy -= 1;
        } else {
            self.energy = 100;
        }
    }

    fn total(&self) -> i64 {
        self.motion.position.x + self.motion.position.y + self.energy
    }
}

fn main() {
    let mut entities: Vec<Rc<RefCell<Entity>>> = Vec::new();
    let mut created: i64 = 0;

    while created < 2_000 {
        entities.push(Rc::new(RefCell::new(Entity::new())));
        created += 1;
    }

    let mut round: i64 = 0;
    while round < 2_000 {
        for entity in &entities {
            entity.borrow_mut().update();
        }
        round += 1;
    }

    let mut checksum: i64 = 0;
    for entity in &entities {
        checksum += entity.borrow().total();
    }
    println!("{}", checksum);
}
