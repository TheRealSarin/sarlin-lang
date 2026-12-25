#[derive(Default)]
struct Transform {
    x: i64,
    y: i64,
    vx: i64,
    vy: i64,
}

impl Transform {
    fn step(&mut self) {
        self.x += self.vx;
        self.y += self.vy;
        if self.x > 1000 {
            self.x = 1000;
            self.vx = -self.vx;
        }
        if self.y > 1000 {
            self.y = 1000;
            self.vy = -self.vy;
        }
    }
}

struct Health {
    hp: i64,
}

impl Health {
    fn damage(&mut self, amount: i64) -> bool {
        self.hp -= amount;
        self.hp <= 0
    }
}

struct Entity {
    transform: Transform,
    health: Health,
    tag: &'static str,
}

impl Entity {
    fn update(&mut self, amount: i64) -> i64 {
        self.transform.step();
        if self.health.damage(amount) {
            return self.transform.x + self.transform.y;
        }
        self.transform.x
    }
}

fn spawn(pool: &mut Vec<Box<Entity>>, count: i64) {
    let mut slot = 0;
    while slot < count {
        pool.push(Box::new(Entity {
            tag: "unit",
            health: Health {
                hp: 40 + slot % 37,
            },
            transform: Transform {
                x: 0,
                y: 0,
                vx: 1 + slot % 3,
                vy: 2 + slot % 5,
            },
        }));
        slot += 1;
    }
}

fn drive(pool: &mut [Box<Entity>], passes: i64) -> i64 {
    let mut checksum = 0;
    let mut pass = 0;
    while pass < passes {
        for (position, entity) in pool.iter_mut().enumerate() {
            checksum += entity.update(position as i64 % 7 + 1);
        }
        pass += 1;
    }
    checksum
}

fn count_expired(pool: &[Box<Entity>]) -> i64 {
    let mut expired = 0;
    for entity in pool.iter() {
        if entity.health.hp <= 0 {
            expired += 1;
        }
    }
    expired
}

fn main() {
    let mut pool: Vec<Box<Entity>> = Vec::new();
    let mut batch = 0;
    let mut created: i64 = 0;
    let mut expired: i64 = 0;
    let mut checksum: i64 = 0;

    while batch < 60_000 {
        pool.clear();
        spawn(&mut pool, 512);
        created += pool.len() as i64;
        checksum += drive(&mut pool, 8);
        expired += count_expired(&pool);
        batch += 1;
    }

    println!("{}", created);
    println!("{}", expired);
    println!("{}", checksum);
    println!("{}", pool.len());
    println!("{}", created + expired + checksum);
}
