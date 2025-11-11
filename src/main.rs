use rayon::prelude::*;
use regex::Regex;
use rustc_hash::FxHashMap as HashMap;
use std::cmp;
use std::fs;

pub struct Sketch {
    pub num_rows: u32,
    pub num_cols: u32,
    pub buckets: Vec<u64>,
}

impl Sketch {
    pub fn create(num_rows: u32, num_cols: u32) -> Self {
        Self {
            num_rows,
            num_cols,
            buckets: vec![0; (num_rows * num_cols) as usize],
        }
    }

    pub fn create_with_bounds(error_rate: f32, confidence: f32) -> Self {
        let num_cols = (std::f32::consts::E / error_rate).ceil();
        let num_rows = (1.0 / (1.0 - confidence)).ln().ceil();
        Self::create(num_rows as u32, num_cols as u32)
    }

    pub fn add_word(&mut self, word: String) {
        for row_idx in 0..self.num_rows {
            let hashed_value = hash_word(word.clone(), row_idx);
            let col_idx = hashed_value % self.num_cols as u64;
            let idx = self.get_flat_idx(row_idx, col_idx as u32);
            self.buckets[idx] = self.buckets[idx] + 1;
        }
    }

    pub fn check(&self, word: &str) -> u64 {
        let mut count = u64::MAX;
        for row_idx in 0..self.num_rows {
            let hashed_value = hash_word(word.to_string(), row_idx);
            let col_idx = hashed_value % self.num_cols as u64;
            let idx = self.get_flat_idx(row_idx, col_idx as u32);
            count = cmp::min(count, self.buckets[idx]);
        }

        count
    }

    fn get_flat_idx(&self, row_idx: u32, col_idx: u32) -> usize {
        (row_idx * self.num_cols + col_idx) as usize
    }
}

fn hash_word(word: String, seed: u32) -> u64 {
    xxhash_rust::xxh3::xxh3_64_with_seed(word.as_bytes(), seed as u64)
}

fn to_words(txt: String) -> Vec<String> {
    txt.par_lines()
        .flat_map(|line| line.split(' ').map(stem).collect::<Vec<_>>())
        .collect()
}

fn count_words(words: Vec<String>) -> HashMap<String, u32> {
    let word_count = words
        .into_par_iter()
        .fold(HashMap::default, |mut map, word| {
            *map.entry(word).or_insert(0) += 1;
            map
        })
        .reduce(HashMap::default, |mut a, b| {
            for (word, count) in b {
                *a.entry(word).or_insert(0) += count;
            }
            a
        });

    word_count
}

fn stem(word: &str) -> String {
    // Convert word to lowercase
    let word = word.to_lowercase();

    // Remove non-alpha characters
    let re = Regex::new(r"[^a-z]").expect("should be a valid regex");
    let word = re.replace_all(word.as_str(), "");

    // Extract root word from common english words
    let mut word = word.to_string();
    if word.ends_with("ing") && word.len() > 4 {
        word = (&word[..word.len() - 3]).to_string();
    }
    if word.ends_with("ed") && word.len() > 3 {
        word = (&word[..word.len() - 2]).to_string();
    }
    if word.ends_with("s") && word.len() > 3 && !word.ends_with("ss") {
        word = (&word[..word.len() - 1]).to_string();
    }
    if word.ends_with("ly") && word.len() > 3 {
        word = (&word[..word.len() - 2]).to_string();
    }
    if word.ends_with("er") && word.len() > 4 {
        word = (&word[..word.len() - 2]).to_string();
    }
    if word.ends_with("est") && word.len() > 4 {
        word = (&word[..word.len() - 3]).to_string();
    }

    word
}

fn main() {
    let file_path = "./wodehouse-full.txt";
    println!("Reading the file {}", file_path);

    let contents = fs::read_to_string(file_path).expect("Should be able to read file");
    println!("Converting file to words");
    let all_words = to_words(contents);
    println!("Computing exact counts");
    let all_exact_counts = count_words(all_words.clone());

    println!("Computing sketched count");
    let mut sketch = Sketch::create_with_bounds(0.0005, 0.99);
    for word in all_words {
        sketch.add_word(word);
    }

    let words_to_test = ["beetle"];
    println!("Word\t\tExact Count\t\tSketched Count");
    for word in words_to_test {
        println!(
            "{}\t\t{}\t\t{}",
            word,
            all_exact_counts
                .get(word)
                .expect("should find word in all counts"),
            sketch.check(word)
        );
    }
}

#[cfg(test)]
mod hashing {
    use crate::hash_word;
    #[test]
    fn hash_word_simple() {
        let seed = 42;
        let word = "Hello Universe".to_string();
        let hashed_value = hash_word(word, seed);
        assert_eq!(hashed_value, 13106983935045430576);
    }
}

#[cfg(test)]
mod sketch_test {
    use crate::Sketch;

    #[test]
    fn test_create() {
        let sketch = Sketch::create(3, 5);
        assert_eq!(sketch.num_rows, 3);
        assert_eq!(sketch.num_cols, 5);
        assert_eq!(
            sketch.buckets,
            vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
        );
    }

    #[test]
    fn test_create_with_bounds() {
        let sketch = Sketch::create_with_bounds(0.0005, 0.99);
        assert_eq!(sketch.num_rows, 5);
        assert_eq!(sketch.num_cols, 5437);
        assert_eq!(sketch.buckets, vec![0; 5 * 5437]);
    }

    #[test]
    fn test_add_word() {
        let mut sketch = Sketch::create(3, 5);
        sketch.add_word("universe".to_string());
        assert_eq!(sketch.num_rows, 3);
        assert_eq!(sketch.num_cols, 5);
        assert_eq!(
            sketch.buckets,
            vec![1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0]
        );
    }

    #[test]
    fn test_count_word() {
        let sketch = Sketch {
            num_rows: 3,
            num_cols: 5,
            buckets: vec![1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0],
        };
        let cnt = sketch.check("universe");
        assert_eq!(cnt, 1);
    }
}

#[cfg(test)]
mod stem_test {
    use crate::stem;
    #[test]
    fn stem_word_with_numbers() {
        let word = "hello123";
        let stemmed_word = stem(word);
        assert_eq!(stemmed_word, "hello");
    }

    #[test]
    fn stem_word_with_spaces() {
        let word = "hel l  o";
        let stemmed_word = stem(word);
        assert_eq!(stemmed_word, "hello");
    }

    #[test]
    fn stem_word_ending_with_and() {
        let word = "walking";
        let stemmed_word = stem(word);
        assert_eq!(stemmed_word, "walk");
    }
}
