use std::collections::HashMap;
use std::fs;

fn to_words(txt: String) -> Vec<String> {
    let mut words = vec![];
    let lines = txt
        .split("\n")
        .map(|w| w.to_string())
        .collect::<Vec<String>>();

    for line in lines {
        for word in line.split(" ") {
            words.push(word.trim().to_lowercase());
        }
    }

    return words;
}

fn count_words(words: Vec<String>) -> HashMap<String, u32> {
    let mut word_count = HashMap::new();
    for word in words {
        word_count.entry(word).and_modify(|c| *c += 1).or_insert(1);
    }

    word_count
}

fn main() {
    let file_path = "./wodehouse.txt";
    println!("Reading the file {}", file_path);

    let contents = fs::read_to_string(file_path).expect("Should be able to read file");
    println!("exact counts: {:?}", count_words(to_words(contents)));
}
