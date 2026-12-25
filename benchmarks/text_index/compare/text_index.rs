use std::collections::HashMap;

const VOCABULARY: [&str; 16] = [
    "alpha", "beta", "gamma", "delta",
    "io", "keyboard", "monitor", "mouse",
    "dock", "concurrency", "throughput", "latency",
    "cache", "pipeline", "allocator", "vectorisation",
];

struct Random {
    seed: i64,
}

impl Random {
    fn next(&mut self, limit: i64) -> i64 {
        self.seed = (self.seed * 1103515245 + 12345) % 2147483648;
        self.seed / 65536 % limit
    }
}

#[derive(Default)]
struct WordStats {
    total_words: i64,
    total_characters: i64,
    longest: i64,
}

impl WordStats {
    fn observe(&mut self, word: &str) {
        let size = word.len() as i64;
        self.total_words += 1;
        self.total_characters += size;
        if size > self.longest {
            self.longest = size;
        }
    }
}

struct Corpus {
    random: Random,
}

impl Corpus {
    fn document(&mut self, words: i64) -> String {
        let mut text = VOCABULARY[self.random.next(16) as usize].to_string();
        let mut written = 1;
        while written < words {
            text = text + " " + VOCABULARY[self.random.next(16) as usize];
            written += 1;
        }
        text
    }
}

#[derive(Default)]
struct Index {
    word_stats: WordStats,
    counts: HashMap<String, i64>,
    documents: i64,
}

impl Index {
    fn ingest(&mut self, text: &str) {
        for word in text.split(' ') {
            let seen = self.counts.get(word).copied().unwrap_or(0);
            self.counts.insert(word.to_string(), seen + 1);
            self.word_stats.observe(word);
        }
        self.documents += 1;
    }

    fn frequency(&self, word: &str) -> i64 {
        self.counts.get(word).copied().unwrap_or(0)
    }

    fn checksum(&self) -> i64 {
        self.word_stats.total_words
            + self.word_stats.total_characters
            + self.word_stats.longest
            + self.counts.len() as i64
            + self.documents
    }
}

fn main() {
    let mut corpus = Corpus {
        random: Random { seed: 12345 },
    };
    let mut index = Index::default();
    let mut document = 0;

    while document < 1_000_000 {
        let text = corpus.document(12);
        index.ingest(&text);
        document += 1;
    }

    println!("{}", index.word_stats.total_words);
    println!("{}", index.word_stats.total_characters);
    println!("{}", index.word_stats.longest);
    println!("{}", index.counts.len());
    println!("{}", index.documents);
    println!("{}", index.frequency("keyboard"));
    println!("{}", index.frequency("io"));
    println!("{}", index.checksum());
}
